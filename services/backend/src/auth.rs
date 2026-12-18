use crate::{
    AppState,
    error::{ApiError, Result},
};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use axum::{
    Json,
    extract::{ConnectInfo, FromRequestParts, State},
    http::request::Parts,
};
use chrono::Utc;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use std::{
    net::SocketAddr,
    time::{Duration, Instant},
};
use uuid::Uuid;

#[derive(Clone, Debug, FromRow)]
pub struct Actor {
    pub id: Uuid,
    pub username: String,
    pub display_name: String,
    pub role: String,
    pub token_hash: String,
}
impl Actor {
    pub fn admin(&self) -> Result<()> {
        if self.role == "ADMIN" {
            Ok(())
        } else {
            Err(ApiError::forbidden())
        }
    }
    pub fn manager(&self) -> Result<()> {
        if self.role != "STAFF" {
            Ok(())
        } else {
            Err(ApiError::forbidden())
        }
    }
    pub async fn scope<'e>(&self, executor: impl sqlx::Executor<'e, Database = sqlx::Postgres>, warehouse: Uuid) -> Result<()> {
        let allowed:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM warehouses w WHERE w.id=$1 AND ($2 OR EXISTS(SELECT 1 FROM user_warehouses uw WHERE uw.user_id=$3 AND uw.warehouse_id=w.id)))").bind(warehouse).bind(self.role=="ADMIN").bind(self.id).fetch_one(executor).await?;
        if allowed {
            Ok(())
        } else {
            Err(ApiError::forbidden())
        }
    }
    pub async fn view(&self, pool: &sqlx::PgPool) -> Result<Value> {
        let warehouses:Vec<Uuid>=sqlx::query_scalar("SELECT id FROM warehouses WHERE $1 OR id IN (SELECT warehouse_id FROM user_warehouses WHERE user_id=$2) ORDER BY code").bind(self.role=="ADMIN").bind(self.id).fetch_all(pool).await?;
        Ok(
            json!({"id":self.id,"username":self.username,"display_name":self.display_name,"role":self.role,"warehouse_ids":warehouses}),
        )
    }
}
impl FromRequestParts<AppState> for Actor {
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self> {
        let token = parts
            .headers
            .get("authorization")
            .and_then(|h| h.to_str().ok())
            .and_then(|h| h.strip_prefix("Bearer "))
            .filter(|t| t.len() == 64)
            .ok_or_else(ApiError::unauthorized)?;
        sqlx::query_as::<_,Actor>("SELECT u.id,u.username,u.display_name,r.name role,s.token_hash FROM sessions s JOIN users u ON u.id=s.user_id JOIN user_roles ur ON ur.user_id=u.id JOIN roles r ON r.id=ur.role_id WHERE s.token_hash=$1 AND s.expires_at>now() AND u.active")
            .bind(hash_token(token)).fetch_optional(&state.pool).await?.ok_or_else(ApiError::unauthorized)
    }
}
pub fn hash_token(token: &str) -> String {
    format!("{:x}", Sha256::digest(token.as_bytes()))
}
pub fn hash_password(password: &str) -> Result<String> {
    let salt = SaltString::encode_b64(Uuid::new_v4().as_bytes())
        .map_err(|_| ApiError::bad("Không tạo được salt"))?;
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|_| ApiError::bad("Không băm được mật khẩu"))
}
pub fn validate_password(password: &str) -> Result<()> {
    if !(12..=128).contains(&password.len()) {
        Err(ApiError::bad("Mật khẩu phải có 12–128 byte"))
    } else {
        Ok(())
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Login {
    username: String,
    password: String,
}
pub async fn login(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Json(input): Json<Login>,
) -> Result<Json<Value>> {
    if input.username.len() > 64 || input.password.len() > 128 {
        return Err(ApiError::bad("Thông tin đăng nhập quá dài"));
    }
    {
        let mut map = state
            .login_attempts
            .lock()
            .map_err(|_| ApiError::bad("Không thể kiểm tra giới hạn đăng nhập"))?;
        let now = Instant::now();
        map.retain(|_, (start, _)| now.duration_since(*start) < Duration::from_secs(60));
        if map.len() >= 4096 && !map.contains_key(&peer.ip()) {
            return Err(ApiError(
                axum::http::StatusCode::TOO_MANY_REQUESTS,
                "RATE_LIMITED",
                "Thử lại sau".into(),
            ));
        }
        let entry = map.entry(peer.ip()).or_insert((now, 0));
        entry.1 += 1;
        if entry.1 > 10 {
            return Err(ApiError(
                axum::http::StatusCode::TOO_MANY_REQUESTS,
                "RATE_LIMITED",
                "Vượt giới hạn đăng nhập; thử lại sau 60 giây".into(),
            ));
        }
    }
    let row: Option<(Uuid, String)> =
        sqlx::query_as("SELECT id,password_hash FROM users WHERE username=$1 AND active")
            .bind(input.username)
            .fetch_optional(&state.pool)
            .await?;
    let dummy = state.dummy_password.clone();
    let hash = row.as_ref().map(|r| r.1.clone()).unwrap_or(dummy);
    let valid = tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash)
            .map(|h| {
                Argon2::default()
                    .verify_password(input.password.as_bytes(), &h)
                    .is_ok()
            })
            .unwrap_or(false)
    })
    .await
    .unwrap_or(false);
    let id = row
        .filter(|_| valid)
        .map(|r| r.0)
        .ok_or_else(ApiError::unauthorized)?;
    let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let expires = Utc::now() + chrono::Duration::hours(8);
    sqlx::query("INSERT INTO sessions(token_hash,user_id,expires_at) VALUES($1,$2,$3)")
        .bind(hash_token(&token))
        .bind(id)
        .bind(expires)
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({"token":token,"expires_at":expires})))
}
pub async fn me(State(state): State<AppState>, actor: Actor) -> Result<Json<Value>> {
    Ok(Json(actor.view(&state.pool).await?))
}
pub async fn logout(State(state): State<AppState>, actor: Actor) -> Result<Json<Value>> {
    sqlx::query("DELETE FROM sessions WHERE token_hash=$1")
        .bind(actor.token_hash)
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({"ok":true})))
}
