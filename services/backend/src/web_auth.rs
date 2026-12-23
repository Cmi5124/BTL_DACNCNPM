//! Consumer web authentication. The account allow-list is mounted read-only.
//! No linking by display name, client-provided UUID, or unverified email.
use crate::{
    AppState, auth,
    error::{ApiError, Result},
};
use argon2::password_hash::Encoding;
use axum::{
    Json,
    extract::{ConnectInfo, State},
    http::StatusCode,
};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    net::SocketAddr,
    sync::Mutex,
    time::{Duration, Instant},
};
use uuid::Uuid;

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Settings {
    #[serde(default)]
    accounts: Vec<Account>,
    google: Option<Google>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Account {
    user_id: Uuid,
    gmail: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Google {
    client_id: String,
    client_secret: String,
}
const REDIRECT: &str = "http://127.0.0.1:5174/";
const TTL: Duration = Duration::from_secs(300);

fn unavailable() -> ApiError {
    ApiError(
        StatusCode::SERVICE_UNAVAILABLE,
        "AUTH_UNAVAILABLE",
        "Kênh đăng nhập chưa sẵn sàng. Vui lòng thử lại sau hoặc liên hệ quản trị viên.".into(),
    )
}
fn denied() -> ApiError {
    ApiError(
        StatusCode::UNAUTHORIZED,
        "LOGIN_DENIED",
        "Thông tin đăng nhập không đúng hoặc tài khoản chưa được cấp quyền.".into(),
    )
}
fn limited() -> ApiError {
    ApiError(
        StatusCode::TOO_MANY_REQUESTS,
        "RATE_LIMITED",
        "Vui lòng đợi trước khi đăng nhập lại.".into(),
    )
}
const SCHOOL_DOMAIN: &str = "eaut.edu.vn";

fn login_email(value: &str) -> Option<String> {
    let value = value.trim().to_ascii_lowercase();
    let (local, domain) = value.split_once('@')?;
    if !(1..=64).contains(&local.len())
        || local.starts_with('.')
        || local.ends_with('.')
        || local.contains("..")
        || !local
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.')
    {
        return None;
    }
    match domain {
        "gmail.com" => Some(format!("{}@gmail.com", local.replace('.', ""))),
        // Workspace addresses, unlike personal Gmail, can differ by a dot.
        SCHOOL_DOMAIN => Some(value),
        _ => None,
    }
}
impl Settings {
    fn parse(raw: &str) -> Option<Self> {
        let mut config: Self = serde_json::from_str(raw).ok()?;
        let mut ids = HashSet::new();
        let mut addresses = HashSet::new();
        for a in &mut config.accounts {
            a.gmail = login_email(&a.gmail)?;
            if !ids.insert(a.user_id) || !addresses.insert(a.gmail.clone()) {
                return None;
            }
        }
        if let Some(g) = &config.google
            && (!g.client_id.ends_with(".apps.googleusercontent.com")
                || g.client_secret.trim().is_empty())
        {
            return None;
        }
        Some(config)
    }
    fn account(&self, address: &str) -> Option<&Account> {
        self.accounts.iter().find(|a| a.gmail == address)
    }
    fn google_account(&self, user: &Value) -> Result<&Account> {
        self.account(&Self::verified_email(user)?).ok_or_else(denied)
    }
    fn verified_email(user: &Value) -> Result<String> {
        let email = user["email"]
            .as_str()
            .and_then(login_email)
            .ok_or_else(denied)?;
        if user["email_verified"] != true
            || (email.split_once('@').map(|(_, domain)| domain) == Some(SCHOOL_DOMAIN)
                && user["hd"].as_str() != Some(SCHOOL_DOMAIN))
            || user["sub"]
                .as_str()
                .is_none_or(|s| s.is_empty() || s.len() > 255)
        {
            return Err(denied());
        }
        Ok(email)
    }
}

struct Flow {
    state: Uuid,
    verifier: String,
    created: Instant,
}
#[derive(Default)]
struct Pending {
    oauth: HashMap<Uuid, Flow>,
}
pub struct WebAuth {
    pub(crate) instance: Uuid,
    settings: Settings,
    client: reqwest::Client,
    pending: Mutex<Pending>,
    #[cfg(test)]
    test_url: Option<String>,
}
impl WebAuth {
    pub fn load(pool: &sqlx::PgPool) -> Option<Self> {
        let path = std::env::var_os("TECHSUPPLY_WEB_AUTH_FILE");
        if path.is_none()
            && pool.connect_options().get_database() != Some("ai_ims_test_consumer_47")
        {
            return None;
        }
        let settings = path
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| Settings::parse(&s))
            .unwrap_or_else(|| {
                tracing::warn!(
                    "Web login disabled: missing or invalid web authentication configuration"
                );
                Settings::default()
            });
        Some(Self::new(settings))
    }
    fn new(settings: Settings) -> Self {
        Self {
            instance: Uuid::new_v4(),
            settings,
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .expect("auth client"),
            pending: Mutex::default(),
            #[cfg(test)]
            test_url: None,
        }
    }
    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Pending>> {
        self.pending.lock().map_err(|_| unavailable())
    }
    fn url(&self, endpoint: &str) -> String {
        #[cfg(test)]
        if let Some(local) = &self.test_url {
            return format!("{local}{}", reqwest::Url::parse(endpoint).unwrap().path());
        }
        endpoint.to_owned()
    }
}
fn web(state: &AppState) -> Result<&WebAuth> {
    state.web_auth.as_deref().ok_or_else(unavailable)
}
pub async fn options(State(state): State<AppState>) -> Result<Json<Value>> {
    let cfg = &web(&state)?.settings;
    Ok(Json(
        json!({"google":!cfg.accounts.is_empty() && cfg.google.is_some()}),
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Credentials {
    gmail: String,
    password: String,
}
pub async fn gmail_login(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Json(input): Json<Credentials>,
) -> Result<Json<Value>> {
    let service = web(&state)?;
    service.settings.google.as_ref().ok_or_else(unavailable)?;
    auth::throttle(&state, peer)?;
    if input.gmail.len() > 128 || input.password.len() > 128 {
        return Err(denied());
    }
    let email = login_email(&input.gmail).ok_or_else(denied)?;
    let account = service.settings.account(&email).map(|a| a.user_id);
    let row:Option<(Uuid, String, DateTime<Utc>)>=sqlx::query_as(
        "SELECT u.id,w.password_hash,w.password_changed_at
         FROM web_identities w JOIN users u ON u.id=w.user_id
         WHERE u.active AND u.id=$1 AND w.gmail=$2 AND w.password_hash IS NOT NULL AND w.password_changed_at IS NOT NULL")
         .bind(account).bind(email).fetch_optional(&state.pool).await?;
    let version = row.as_ref().map(|r| r.2);
    let id = auth::check_password(&state, row.map(|(id, h, _)| (id, h)), input.password)
        .await
        .map_err(|_| denied())?;
    auth::issue(&state, id, version).await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Password {
    password: String,
}
pub async fn set_password(
    State(state): State<AppState>,
    actor: auth::Actor,
    Json(input): Json<Password>,
) -> Result<Json<Value>> {
    web(&state)?;
    auth::validate_password(&input.password)?;
    if input.password.trim().is_empty() {
        return Err(ApiError::bad("Mật khẩu không được chỉ chứa khoảng trắng."));
    }
    let hash = tokio::task::spawn_blocking(move || auth::hash_password(&input.password))
        .await
        .map_err(|_| unavailable())??;
    let mut tx = state.pool.begin().await?;
    let updated=sqlx::query("UPDATE web_identities SET password_hash=$1,password_changed_at=clock_timestamp(),
        setup_session=NULL,setup_until=NULL WHERE user_id=$2 AND setup_session=$3 AND setup_until>now()
        AND EXISTS (SELECT 1 FROM sessions WHERE token_hash=$3 AND user_id=$2 AND expires_at>now())")
        .bind(hash).bind(actor.id).bind(&actor.token_hash).execute(&mut *tx).await?;
    if updated.rows_affected() != 1 {
        return Err(ApiError::forbidden());
    }
    sqlx::query("DELETE FROM sessions WHERE user_id=$1 AND token_hash<>$2")
        .bind(actor.id)
        .bind(&actor.token_hash)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(json!({"ok":true})))
}

pub async fn google_start(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
) -> Result<Json<Value>> {
    let service = web(&state)?;
    let g = service.settings.google.as_ref().ok_or_else(unavailable)?;
    auth::throttle(&state, peer)?;
    let verifier = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let challenge = Encoding::B64
        .encode(&Sha256::digest(verifier.as_bytes()), &mut [0; 44])
        .map_err(|_| unavailable())?
        .trim_end_matches('=')
        .replace('+', "-")
        .replace('/', "_");
    let browser = Uuid::new_v4();
    let nonce = Uuid::new_v4();
    let mut url = reqwest::Url::parse("https://accounts.google.com/o/oauth2/v2/auth")
        .map_err(|_| unavailable())?;
    url.query_pairs_mut().extend_pairs([
        ("client_id", g.client_id.as_str()),
        ("redirect_uri", REDIRECT),
        ("response_type", "code"),
        ("scope", "openid email"),
        ("state", &nonce.to_string()),
        ("prompt", "select_account"),
        ("code_challenge", &challenge),
        ("code_challenge_method", "S256"),
    ]);
    let mut pending = service.lock()?;
    pending.oauth.retain(|_, f| f.created.elapsed() < TTL);
    if pending.oauth.len() >= 1024 {
        return Err(limited());
    }
    pending.oauth.insert(
        browser,
        Flow {
            state: nonce,
            verifier,
            created: Instant::now(),
        },
    );
    Ok(Json(
        json!({"url":url.as_str(),"browser":browser,"state":nonce}),
    ))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Callback {
    browser: Uuid,
    state: Uuid,
    code: String,
}
pub async fn google_finish(
    State(state): State<AppState>,
    Json(input): Json<Callback>,
) -> Result<Json<Value>> {
    let service = web(&state)?;
    let g = service.settings.google.as_ref().ok_or_else(unavailable)?;
    let flow = service
        .lock()?
        .oauth
        .remove(&input.browser)
        .filter(|f| f.state == input.state && f.created.elapsed() < TTL)
        .ok_or_else(denied)?;
    if input.code.is_empty() || input.code.len() > 2048 {
        return Err(denied());
    }
    let response = service
        .client
        .post(service.url("https://oauth2.googleapis.com/token"))
        .form(&[
            ("client_id", &g.client_id[..]),
            ("client_secret", &g.client_secret),
            ("redirect_uri", REDIRECT),
            ("grant_type", "authorization_code"),
            ("code", &input.code),
            ("code_verifier", &flow.verifier),
        ])
        .send()
        .await
        .map_err(|_| unavailable())?;
    if !response.status().is_success() {
        return Err(denied());
    }
    let tokens: Value = response.json().await.map_err(|_| unavailable())?;
    let access = tokens["access_token"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(denied)?;
    // Only the access token from our own code exchange may be used at UserInfo.
    let profile: Value = service
        .client
        .get(service.url("https://openidconnect.googleapis.com/v1/userinfo"))
        .bearer_auth(access)
        .send()
        .await
        .map_err(|_| unavailable())?
        .error_for_status()
        .map_err(|_| denied())?
        .json()
        .await
        .map_err(|_| unavailable())?;
    let account = service.settings.google_account(&profile)?;
    // A verified address can only claim its provisioned staff record. Never relink a subject.
    let sub = profile["sub"].as_str().ok_or_else(denied)?;
    sqlx::query(
        "INSERT INTO web_identities(user_id,gmail,google_sub)
        SELECT id,$2,$3 FROM users WHERE id=$1 AND active ON CONFLICT DO NOTHING",
    )
    .bind(account.user_id)
    .bind(&account.gmail)
    .bind(sub)
    .execute(&state.pool)
    .await?;
    let linked: Option<bool> = sqlx::query_scalar(
        "SELECT password_hash IS NOT NULL FROM web_identities
        WHERE user_id=$1 AND gmail=$2 AND google_sub=$3",
    )
    .bind(account.user_id)
    .bind(&account.gmail)
    .bind(sub)
    .fetch_optional(&state.pool)
    .await?;
    let has_password = linked.ok_or_else(denied)?;
    let Json(mut session) = auth::issue(&state, account.user_id, None).await?;
    let token = session["token"].as_str().ok_or_else(unavailable)?;
    sqlx::query("UPDATE web_identities SET setup_session=$1,setup_until=now()+interval '5 minutes' WHERE user_id=$2")
        .bind(auth::session_hash(&state,token)).bind(account.user_id).execute(&state.pool).await?;
    session["has_password"] = json!(has_password);
    Ok(Json(session))
}
#[cfg(test)]
mod tests;
