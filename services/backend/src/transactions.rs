use crate::{
    AppState,
    auth::{Actor, WebDuty},
    error::{ApiError, Result},
    master::{ListQuery, log, price},
};
use axum::{
    Json,
    extract::{Path, Query, State},
};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    product_id: Uuid,
    quantity: i64,
    unit_cost: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    warehouse_id: Uuid,
    supplier_id: Option<Uuid>,
    kind: String,
    notes: String,
    items: Vec<Item>,
    occurred_at: Option<DateTime<Utc>>,
}
impl Input {
    fn validate(&self) -> Result<()> {
        if self.occurred_at.is_some_and(|date| {
            date < DateTime::parse_from_rfc3339("2000-01-01T00:00:00+07:00")
                .expect("valid business date boundary")
                .to_utc()
                || date > Utc::now() + chrono::Duration::minutes(5)
        }) {
            return Err(ApiError::bad(
                "Ngày nghiệp vụ phải từ năm 2000 đến thời điểm hiện tại",
            ));
        }
        if !["IN", "OUT"].contains(&self.kind.as_str())
            || self.notes.chars().count() > 2000
            || self.items.is_empty()
            || self.items.len() > 100
        {
            return Err(ApiError::bad(
                "Loại phiếu, ghi chú hoặc số dòng không hợp lệ",
            ));
        }
        let mut seen = std::collections::HashSet::new();
        for item in &self.items {
            if !(1..=1_000_000_000).contains(&item.quantity) || !seen.insert(item.product_id) {
                return Err(ApiError::bad(
                    "Số lượng phải nguyên dương; không lặp sản phẩm",
                ));
            }
            price(&item.unit_cost)?;
        }
        Ok(())
    }
}
async fn items(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    id: Uuid,
    items: Vec<Item>,
) -> Result<()> {
    for line in items {
        let active: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM products WHERE id=$1 AND active)")
                .bind(line.product_id)
                .fetch_one(&mut **tx)
                .await?;
        if !active {
            return Err(ApiError::bad("Sản phẩm không tồn tại hoặc ngừng hoạt động"));
        }
        sqlx::query("INSERT INTO stock_transaction_items(transaction_id,product_id,quantity,unit_cost) VALUES($1,$2,$3,$4)").bind(id).bind(line.product_id).bind(line.quantity).bind(price(&line.unit_cost)?).execute(&mut **tx).await?;
    }
    Ok(())
}
pub async fn create(
    State(state): State<AppState>,
    actor: Actor,
    Json(input): Json<Input>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Prepare)?;
    input.validate()?;
    actor.scope(&state.pool, input.warehouse_id).await?;
    let id = Uuid::new_v4();
    let mut tx = state.pool.begin().await?;
    let active: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM warehouses WHERE id=$1 AND active)")
            .bind(input.warehouse_id)
            .fetch_one(&mut *tx)
            .await?;
    if !active {
        return Err(ApiError::bad("Kho ngừng hoạt động"));
    }
    sqlx::query("INSERT INTO stock_transactions(id,code,warehouse_id,supplier_id,kind,notes,created_by,occurred_at) VALUES($1,$2,$3,$4,$5,$6,$7,coalesce($8,now()))").bind(id).bind(format!("{}-{}",input.kind,id.simple())).bind(input.warehouse_id).bind(input.supplier_id).bind(input.kind).bind(input.notes).bind(actor.id).bind(input.occurred_at).execute(&mut *tx).await?;
    items(&mut tx, id, input.items).await?;
    log(
        &mut tx,
        actor.id,
        Some(input.warehouse_id),
        "CREATE",
        "transaction",
        id,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({"id":id,"status":"DRAFT"})))
}
pub async fn edit(
    State(state): State<AppState>,
    actor: Actor,
    Path(id): Path<Uuid>,
    Json(input): Json<Input>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Prepare)?;
    input.validate()?;
    let mut tx = state.pool.begin().await?;
    let (warehouse, creator, status): (Uuid, Uuid, String) = sqlx::query_as(
        "SELECT warehouse_id,created_by,status FROM stock_transactions WHERE id=$1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(ApiError::missing)?;
    actor.scope(&mut *tx, warehouse).await?;
    if actor.role == "STAFF" && creator != actor.id {
        return Err(ApiError::forbidden());
    }
    if status != "DRAFT" || warehouse != input.warehouse_id {
        return Err(ApiError::conflict("Chỉ sửa phiếu nháp trong cùng kho"));
    }
    sqlx::query("UPDATE stock_transactions SET supplier_id=$2,kind=$3,notes=$4,occurred_at=coalesce($5,occurred_at),updated_at=now() WHERE id=$1").bind(id).bind(input.supplier_id).bind(input.kind).bind(input.notes).bind(input.occurred_at).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM transaction_item_allocations WHERE item_id IN (SELECT id FROM stock_transaction_items WHERE transaction_id=$1)")
        .bind(id).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM stock_transaction_items WHERE transaction_id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    items(&mut tx, id, input.items).await?;
    log(
        &mut tx,
        actor.id,
        Some(warehouse),
        "EDIT",
        "transaction",
        id,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({"id":id})))
}
pub async fn transition(
    State(state): State<AppState>,
    actor: Actor,
    Path((id, action)): Path<(Uuid, String)>,
) -> Result<Json<Value>> {
    if !["submit", "cancel", "post"].contains(&action.as_str()) {
        return Err(ApiError::missing());
    }
    if action == "submit" {
        actor.web_duty(&state, WebDuty::Prepare)?;
    } else {
        actor.web_duty(&state, WebDuty::ReviewStock)?;
    }
    if action == "post" {
        actor.manager()?
    }
    for attempt in 0..3 {
        match transition_once(&state, &actor, id, &action).await {
            Err(PostError::Retry) if attempt < 2 => {
                tokio::time::sleep(std::time::Duration::from_millis(20 * (attempt + 1))).await
            }
            Err(PostError::Retry) => {
                return Err(ApiError::conflict("Xung đột ghi sổ; vui lòng thử lại"));
            }
            Err(PostError::Api(e)) => return Err(e),
            Ok(value) => return Ok(Json(value)),
        }
    }
    Err(ApiError::conflict("Không ghi sổ được"))
}
enum PostError {
    Api(ApiError),
    Retry,
}
impl From<ApiError> for PostError {
    fn from(e: ApiError) -> Self {
        Self::Api(e)
    }
}
impl From<sqlx::Error> for PostError {
    fn from(e: sqlx::Error) -> Self {
        if let sqlx::Error::Database(ref db) = e
            && ["40P01", "40001"].contains(&db.code().unwrap_or_default().as_ref())
        {
            return Self::Retry;
        }
        Self::Api(e.into())
    }
}
async fn transition_once(
    state: &AppState,
    actor: &Actor,
    id: Uuid,
    action: &str,
) -> std::result::Result<Value, PostError> {
    let mut tx = state.pool.begin().await?;
    let (warehouse, creator, status): (Uuid, Uuid, String) = sqlx::query_as(
        "SELECT warehouse_id,created_by,status FROM stock_transactions WHERE id=$1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(ApiError::missing)?;
    actor.scope(&mut *tx, warehouse).await?;
    if actor.role == "STAFF" && creator != actor.id {
        return Err(ApiError::forbidden().into());
    }
    let next = match action {
        "submit" if status == "DRAFT" => "PENDING",
        "cancel" if status == "PENDING" || (state.web_auth.is_none() && status == "DRAFT") => {
            "CANCELLED"
        }
        "post" if ["PENDING", "POSTED"].contains(&status.as_str()) => "POSTED",
        _ => return Err(ApiError::conflict("Chuyển trạng thái không hợp lệ").into()),
    };
    if action == "post" {
        sqlx::query("SELECT post_stock($1,$2)")
            .bind(id)
            .bind(actor.id)
            .execute(&mut *tx)
            .await?;
    } else {
        sqlx::query("UPDATE stock_transactions SET status=$2,updated_at=now() WHERE id=$1")
            .bind(id)
            .bind(next)
            .execute(&mut *tx)
            .await?;
        log(
            &mut tx,
            actor.id,
            Some(warehouse),
            action,
            "transaction",
            id,
        )
        .await?;
    }
    tx.commit().await?;
    Ok(json!({"id":id,"status":next}))
}
pub async fn list(
    State(state): State<AppState>,
    actor: Actor,
    Query(q): Query<ListQuery>,
) -> Result<Json<Value>> {
    if actor.role == "ADMIN" && q.status.as_deref() == Some("PENDING") {
        actor.web_duty(&state, WebDuty::ReviewStock)?;
    } else {
        actor.web_duty(&state, WebDuty::Operations)?;
    }
    let (limit, offset) = q.pagination()?;
    if let Some(w) = q.warehouse_id {
        actor.scope(&state.pool, w).await?
    }
    if q.start.zip(q.end).is_some_and(|(a, b)| a > b) {
        return Err(ApiError::bad("Ngày bắt đầu phải trước ngày kết thúc"));
    }
    let mut result=sqlx::query_scalar::<_,Value>("WITH filtered AS (SELECT to_jsonb(t)||jsonb_build_object('warehouse_name',w.name) item,t.occurred_at,t.id FROM stock_transactions t JOIN warehouses w ON w.id=t.warehouse_id WHERE (NOT $11::boolean OR t.created_by=$2) AND ($1 OR t.warehouse_id IN (SELECT warehouse_id FROM user_warehouses WHERE user_id=$2)) AND ($3::uuid IS NULL OR t.warehouse_id=$3) AND ($4::text IS NULL OR t.status=$4) AND ($5::text IS NULL OR t.kind=$5) AND ($6::date IS NULL OR t.occurred_at >= $6::date::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh') AND ($7::date IS NULL OR t.occurred_at < ($7::date+1)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh') AND ($10='' OR t.code ILIKE '%'||$10||'%' OR t.notes ILIKE '%'||$10||'%')) SELECT jsonb_build_object('items',coalesce((SELECT jsonb_agg(item ORDER BY occurred_at DESC,id) FROM (SELECT * FROM filtered ORDER BY occurred_at DESC,id LIMIT $8 OFFSET $9) p),'[]'),'total',(SELECT count(*) FROM filtered))")
        .bind(actor.role=="ADMIN").bind(actor.id).bind(q.warehouse_id).bind(q.status).bind(q.kind).bind(q.start).bind(q.end).bind(limit).bind(offset).bind(q.search.unwrap_or_default()).bind(crate::analytics::own_documents(&state, &actor)).fetch_one(&state.pool).await?;
    result["page"] = json!(q.page.unwrap_or(1));
    result["page_size"] = json!(limit);
    Ok(Json(result))
}
pub(crate) async fn check_stock_read(state: &AppState, actor: &Actor, id: Uuid) -> Result<()> {
    let pending_only = state.web_auth.is_some() && actor.role == "ADMIN";
    actor.web_duty(
        state,
        if pending_only {
            WebDuty::ReviewStock
        } else {
            WebDuty::Operations
        },
    )?;
    let warehouse: Uuid = sqlx::query_scalar(
        "SELECT warehouse_id FROM stock_transactions WHERE id=$1
                            AND (NOT $2::boolean OR created_by=$3)
                            AND (NOT $4::boolean OR status='PENDING')",
    )
    .bind(id)
    .bind(crate::analytics::own_documents(state, actor))
    .bind(actor.id)
    .bind(pending_only)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(ApiError::missing)?;
    actor.scope(&state.pool, warehouse).await
}

pub async fn detail(
    State(state): State<AppState>,
    actor: Actor,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>> {
    check_stock_read(&state, &actor, id).await?;
    let data:Value=sqlx::query_scalar("SELECT to_jsonb(t)||jsonb_build_object('items',(SELECT jsonb_agg(to_jsonb(i)||jsonb_build_object('unit_cost',i.unit_cost::text,'posted_unit_cost',i.posted_unit_cost::text,'sku',p.sku,'name',p.name)) FROM stock_transaction_items i JOIN products p ON p.id=i.product_id WHERE i.transaction_id=t.id)) FROM stock_transactions t WHERE id=$1").bind(id).fetch_one(&state.pool).await?;
    Ok(Json(data))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn business_date_lower_bound_is_vietnam_midnight() {
        for (timestamp, accepted) in [
            ("1999-12-31T23:59:59+07:00", false),
            ("2000-01-01T00:00:00+07:00", true),
            ("1999-12-31T17:00:00Z", true),
            ("2099-01-01T00:00:00+07:00", false),
        ] {
            let input = Input {
                warehouse_id: Uuid::new_v4(),
                supplier_id: None,
                kind: "IN".into(),
                notes: String::new(),
                items: vec![Item {
                    product_id: Uuid::new_v4(),
                    quantity: 1,
                    unit_cost: "0".into(),
                }],
                occurred_at: Some(DateTime::parse_from_rfc3339(timestamp).unwrap().to_utc()),
            };
            assert_eq!(input.validate().is_ok(), accepted, "{timestamp}");
        }
    }
}
