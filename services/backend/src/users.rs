use crate::{
    AppState,
    auth::{Actor, hash_password, validate_password},
    error::{ApiError, Result},
    master::{ListQuery, log, text},
};
use axum::{
    Json,
    extract::{Path, Query, State},
};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    username: String,
    display_name: String,
    password: Option<String>,
    role: String,
    warehouse_ids: Vec<Uuid>,
    active: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MyProfile {
    display_name: String,
}

pub async fn update_me(
    State(state): State<AppState>,
    actor: Actor,
    Json(input): Json<MyProfile>,
) -> Result<Json<Value>> {
    if state.web_auth.is_none() {
        return Err(ApiError::forbidden());
    }
    let name = input.display_name.trim();
    text(name, 160)?;
    if name.chars().any(char::is_control) {
        return Err(ApiError::bad("Tên hiển thị chứa ký tự không hợp lệ"));
    }
    let mut tx = state.pool.begin().await?;
    let changed = sqlx::query(
        "UPDATE users SET display_name=$1,updated_at=now() WHERE id=$2 AND active
         AND EXISTS(SELECT 1 FROM sessions WHERE user_id=$2 AND token_hash=$3 AND expires_at>now())",
    )
    .bind(name)
    .bind(actor.id)
    .bind(&actor.token_hash)
    .execute(&mut *tx)
    .await?;
    if changed.rows_affected() != 1 {
        return Err(ApiError::unauthorized());
    }
    log(&mut tx, actor.id, None, "UPDATE_PROFILE", "users", actor.id).await?;
    tx.commit().await?;
    Ok(Json(json!({"display_name":name})))
}

pub async fn roles(State(state): State<AppState>, actor: Actor) -> Result<Json<Value>> {
    actor.admin()?;
    Ok(Json(
        json!({"items":sqlx::query_scalar::<_,Value>("SELECT to_jsonb(r) FROM roles r ORDER BY name").fetch_all(&state.pool).await?}),
    ))
}
pub async fn list(
    State(state): State<AppState>,
    actor: Actor,
    Query(q): Query<ListQuery>,
) -> Result<Json<Value>> {
    actor.admin()?;
    let (limit, offset) = q.pagination()?;
    let mut result=sqlx::query_scalar::<_,Value>("WITH filtered AS (SELECT u.username sort_key,jsonb_build_object('id',u.id,'username',u.username,'display_name',u.display_name,'active',u.active,'role',r.name,'warehouse_ids',coalesce((SELECT jsonb_agg(warehouse_id) FROM user_warehouses WHERE user_id=u.id),'[]'::jsonb)) item FROM users u JOIN user_roles ur ON ur.user_id=u.id JOIN roles r ON r.id=ur.role_id WHERE $3='' OR u.username ILIKE '%'||$3||'%' OR u.display_name ILIKE '%'||$3||'%') SELECT jsonb_build_object('items',coalesce((SELECT jsonb_agg(item ORDER BY sort_key) FROM (SELECT * FROM filtered ORDER BY sort_key LIMIT $1 OFFSET $2) p),'[]'),'total',(SELECT count(*) FROM filtered))").bind(limit).bind(offset).bind(q.search.unwrap_or_default()).fetch_one(&state.pool).await?;
    result["page"] = json!(q.page.unwrap_or(1));
    result["page_size"] = json!(limit);
    Ok(Json(result))
}
pub async fn create(
    State(state): State<AppState>,
    actor: Actor,
    Json(input): Json<Input>,
) -> Result<Json<Value>> {
    save(&state, &actor, Uuid::new_v4(), input, true).await
}
pub async fn update(
    State(state): State<AppState>,
    actor: Actor,
    Path(id): Path<Uuid>,
    Json(input): Json<Input>,
) -> Result<Json<Value>> {
    save(&state, &actor, id, input, false).await
}
async fn save(
    state: &AppState,
    actor: &Actor,
    id: Uuid,
    input: Input,
    creating: bool,
) -> Result<Json<Value>> {
    actor.admin()?;
    text(&input.username, 64)?;
    text(&input.display_name, 160)?;
    if input.username.len() < 3
        || !["ADMIN", "MANAGER", "STAFF"].contains(&input.role.as_str())
        || input.warehouse_ids.len() > 100
    {
        return Err(ApiError::bad("Thông tin người dùng không hợp lệ"));
    }
    if !creating && id == actor.id && (!input.active || input.role != "ADMIN") {
        return Err(ApiError::bad(
            "Không thể tự hạ quyền hoặc vô hiệu hóa tài khoản quản trị đang dùng",
        ));
    }
    if creating && input.password.is_none() {
        return Err(ApiError::bad("Thiếu mật khẩu"));
    }
    let password = if let Some(p) = input.password {
        validate_password(&p)?;
        Some(
            tokio::task::spawn_blocking(move || hash_password(&p))
                .await
                .map_err(|_| ApiError::bad("Không tạo được mật khẩu"))??,
        )
    } else {
        None
    };
    let mut tx = state.pool.begin().await?;
    let count = if creating {
        sqlx::query("INSERT INTO users(id,username,display_name,password_hash,active) VALUES($1,$2,$3,$4,$5)").bind(id).bind(input.username).bind(input.display_name).bind(password).bind(input.active).execute(&mut *tx).await?.rows_affected()
    } else {
        sqlx::query("UPDATE users SET username=$2,display_name=$3,password_hash=coalesce($4,password_hash),active=$5,updated_at=now() WHERE id=$1").bind(id).bind(input.username).bind(input.display_name).bind(password).bind(input.active).execute(&mut *tx).await?.rows_affected()
    };
    if count == 0 {
        return Err(ApiError::missing());
    }
    sqlx::query("INSERT INTO user_roles(user_id,role_id) SELECT $1,id FROM roles WHERE name=$2 ON CONFLICT(user_id) DO UPDATE SET role_id=excluded.role_id").bind(id).bind(input.role).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM user_warehouses WHERE user_id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    for warehouse in input.warehouse_ids {
        sqlx::query("INSERT INTO user_warehouses(user_id,warehouse_id) VALUES($1,$2) ON CONFLICT DO NOTHING").bind(id).bind(warehouse).execute(&mut *tx).await?;
    }
    if !creating {
        sqlx::query("DELETE FROM sessions WHERE user_id=$1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    log(
        &mut tx,
        actor.id,
        None,
        if creating { "CREATE" } else { "UPDATE" },
        "users",
        id,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({"id":id})))
}
