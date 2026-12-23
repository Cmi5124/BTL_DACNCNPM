use crate::{
    AppState,
    auth::Actor,
    error::{ApiError, Result},
};
use axum::{
    Json,
    extract::{Path, Query, State},
};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{Value, json};
use std::str::FromStr;
use uuid::Uuid;

#[derive(Deserialize, Default, Clone)]
#[serde(deny_unknown_fields)]
pub struct ListQuery {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    pub search: Option<String>,
    pub category_id: Option<Uuid>,
    pub warehouse_id: Option<Uuid>,
    pub status: Option<String>,
    pub kind: Option<String>,
    pub start: Option<chrono::NaiveDate>,
    pub end: Option<chrono::NaiveDate>,
    pub granularity: Option<String>,
    pub sku: Option<String>,
}
impl ListQuery {
    pub fn pagination(&self) -> Result<(i64, i64)> {
        let page = self.page.unwrap_or(1);
        let size = self.page_size.unwrap_or(50);
        if !(1..=100000).contains(&page)
            || !(1..=100).contains(&size)
            || self.search.as_ref().is_some_and(|s| s.len() > 200)
        {
            return Err(ApiError::bad("Phân trang hoặc chuỗi tìm kiếm không hợp lệ"));
        }
        Ok((size, (page - 1) * size))
    }
}
fn resource(name: &str) -> Result<&'static str> {
    match name {
        "products" => Ok("products"),
        "categories" => Ok("categories"),
        "suppliers" => Ok("suppliers"),
        "warehouses" => Ok("warehouses"),
        _ => Err(ApiError::missing()),
    }
}
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub code: Option<String>,
    pub sku: Option<String>,
    pub name: Option<String>,
    pub category_id: Option<Uuid>,
    pub purchase_price: Option<String>,
    pub address: Option<String>,
    pub contact: Option<String>,
    pub active: Option<bool>,
}
pub fn price(text: &str) -> Result<Decimal> {
    let value =
        Decimal::from_str(text).map_err(|_| ApiError::bad("Đơn giá phải là chuỗi thập phân"))?;
    if value < Decimal::ZERO
        || value.scale() > 6
        || value >= Decimal::from(1_000_000_000_000_000_000_i64)
    {
        return Err(ApiError::bad("Đơn giá nằm ngoài giới hạn"));
    }
    Ok(value)
}
pub fn text(value: &str, max: usize) -> Result<()> {
    if value.trim().is_empty() || value.chars().count() > max || value.contains('\0') {
        Err(ApiError::bad("Nội dung trống hoặc vượt giới hạn"))
    } else {
        Ok(())
    }
}
impl Input {
    fn validate(&self, kind: &str, creating: bool) -> Result<()> {
        if creating
            && (self.name.is_none()
                || (if kind == "products" {
                    self.sku.is_none()
                        || self.category_id.is_none()
                        || self.purchase_price.is_none()
                } else {
                    self.code.is_none()
                }))
        {
            return Err(ApiError::bad("Thiếu trường bắt buộc"));
        }
        if let Some(n) = &self.name {
            text(n, if kind == "products" { 200 } else { 160 })?
        }
        if let Some(c) = &self.code {
            text(c, 40)?
        }
        if let Some(c) = &self.sku {
            text(c, 64)?
        }
        if let Some(p) = &self.purchase_price {
            price(p)?;
        }
        if self.address.as_ref().is_some_and(|v| v.len() > 1000)
            || self.contact.as_ref().is_some_and(|v| v.len() > 500)
        {
            return Err(ApiError::bad("Thông tin liên hệ quá dài"));
        }
        Ok(())
    }
}
pub async fn log(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    actor: Uuid,
    warehouse: Option<Uuid>,
    action: &str,
    entity: &str,
    id: Uuid,
) -> Result<()> {
    sqlx::query("INSERT INTO audit_logs(actor_id,warehouse_id,action,entity_type,entity_id) VALUES($1,$2,$3,$4,$5)").bind(actor).bind(warehouse).bind(action).bind(entity).bind(id).execute(&mut **tx).await?;
    Ok(())
}
pub async fn list(
    State(state): State<AppState>,
    actor: Actor,
    Path(name): Path<String>,
    Query(q): Query<ListQuery>,
) -> Result<Json<Value>> {
    let kind = resource(&name)?;
    let (limit, offset) = q.pagination()?;
    let search = q.search.unwrap_or_default();
    let (projection, filter, order) = if kind == "products" {
        (
            "to_jsonb(t)||jsonb_build_object('purchase_price',t.purchase_price::text)",
            "($1='' OR sku ILIKE '%'||$1||'%' OR name ILIKE '%'||$1||'%') AND ($2::uuid IS NULL OR category_id=$2)",
            "sku",
        )
    } else if kind == "warehouses" {
        (
            "to_jsonb(t)",
            "($1='' OR code ILIKE '%'||$1||'%' OR name ILIKE '%'||$1||'%') AND ($2::uuid IS NULL OR id=$2) AND ($5 OR id IN (SELECT warehouse_id FROM user_warehouses WHERE user_id=$6))",
            "code",
        )
    } else {
        (
            "to_jsonb(t)",
            "($1='' OR code ILIKE '%'||$1||'%' OR name ILIKE '%'||$1||'%') AND $2::uuid IS NULL",
            "code",
        )
    };
    let sql = format!(
        "WITH filtered AS (SELECT {projection} item,{order} sort_key FROM {kind} t WHERE {filter}) SELECT jsonb_build_object('items',coalesce((SELECT jsonb_agg(item ORDER BY sort_key) FROM (SELECT * FROM filtered ORDER BY sort_key LIMIT $3 OFFSET $4) p),'[]'),'total',(SELECT count(*) FROM filtered))"
    );
    let mut query = sqlx::query_scalar::<_, Value>(&sql)
        .bind(search)
        .bind(if kind == "warehouses" {
            q.warehouse_id
        } else {
            q.category_id
        })
        .bind(limit)
        .bind(offset);
    if kind == "warehouses" {
        query = query.bind(actor.role == "ADMIN").bind(actor.id)
    }
    let mut result = query.fetch_one(&state.pool).await?;
    result["page"] = json!(q.page.unwrap_or(1));
    result["page_size"] = json!(limit);
    Ok(Json(result))
}
pub async fn create(
    State(state): State<AppState>,
    actor: Actor,
    Path(name): Path<String>,
    Json(input): Json<Input>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Administration)?;
    let kind = resource(&name)?;
    actor.manager()?;
    if kind == "warehouses" {
        actor.admin()?
    }
    input.validate(kind, true)?;
    let id = Uuid::new_v4();
    let mut tx = state.pool.begin().await?;
    if kind == "products" {
        sqlx::query("INSERT INTO products(id,sku,name,category_id,purchase_price,active) VALUES($1,$2,$3,$4,$5,$6)").bind(id).bind(input.sku).bind(input.name).bind(input.category_id).bind(price(input.purchase_price.as_deref().unwrap_or("0"))?).bind(input.active.unwrap_or(true)).execute(&mut *tx).await?;
    } else if kind == "warehouses" {
        sqlx::query("INSERT INTO warehouses(id,code,name,address,active) VALUES($1,$2,$3,$4,$5)")
            .bind(id)
            .bind(input.code)
            .bind(input.name)
            .bind(input.address.unwrap_or_default())
            .bind(input.active.unwrap_or(true))
            .execute(&mut *tx)
            .await?;
    } else if kind == "suppliers" {
        sqlx::query("INSERT INTO suppliers(id,code,name,contact,active) VALUES($1,$2,$3,$4,$5)")
            .bind(id)
            .bind(input.code)
            .bind(input.name)
            .bind(input.contact.unwrap_or_default())
            .bind(input.active.unwrap_or(true))
            .execute(&mut *tx)
            .await?;
    } else {
        sqlx::query("INSERT INTO categories(id,code,name,active) VALUES($1,$2,$3,$4)")
            .bind(id)
            .bind(input.code)
            .bind(input.name)
            .bind(input.active.unwrap_or(true))
            .execute(&mut *tx)
            .await?;
    }
    log(
        &mut tx,
        actor.id,
        if kind == "warehouses" { Some(id) } else { None },
        "CREATE",
        kind,
        id,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({"id":id})))
}
pub async fn update(
    State(state): State<AppState>,
    actor: Actor,
    Path((name, id)): Path<(String, Uuid)>,
    Json(input): Json<Input>,
) -> Result<Json<Value>> {
    change(&state, &actor, &name, id, input).await
}
pub async fn deactivate(
    State(state): State<AppState>,
    actor: Actor,
    Path((name, id)): Path<(String, Uuid)>,
) -> Result<Json<Value>> {
    change(
        &state,
        &actor,
        &name,
        id,
        Input {
            active: Some(false),
            ..Input::default()
        },
    )
    .await
}
async fn change(
    state: &AppState,
    actor: &Actor,
    name: &str,
    id: Uuid,
    input: Input,
) -> Result<Json<Value>> {
    let kind = resource(name)?;
    actor.web_duty(state, crate::auth::WebDuty::Administration)?;
    actor.manager()?;
    if kind == "warehouses" {
        actor.scope(&state.pool, id).await?
    }
    input.validate(kind, false)?;
    let mut tx = state.pool.begin().await?;
    let count = if kind == "products" {
        sqlx::query("UPDATE products SET sku=coalesce($2,sku),name=coalesce($3,name),category_id=coalesce($4,category_id),purchase_price=coalesce($5,purchase_price),active=coalesce($6,active),updated_at=now() WHERE id=$1").bind(id).bind(input.sku).bind(input.name).bind(input.category_id).bind(input.purchase_price.as_deref().map(price).transpose()?).bind(input.active).execute(&mut *tx).await?.rows_affected()
    } else {
        let extra = if kind == "warehouses" {
            ",address=coalesce($6,address)"
        } else if kind == "suppliers" {
            ",contact=coalesce($6,contact)"
        } else {
            ""
        };
        let sql = format!(
            "UPDATE {kind} SET code=coalesce($2,code),name=coalesce($3,name),active=coalesce($4,active),updated_at=now() WHERE id=$1 AND $5::boolean{dummy}",
            dummy = ""
        );
        let sql = sql.replace(",updated_at", &format!("{extra},updated_at"));
        let mut query = sqlx::query(&sql)
            .bind(id)
            .bind(input.code)
            .bind(input.name)
            .bind(input.active)
            .bind(true);
        if kind == "warehouses" {
            query = query.bind(input.address)
        } else if kind == "suppliers" {
            query = query.bind(input.contact)
        }
        query.execute(&mut *tx).await?.rows_affected()
    };
    if count == 0 {
        return Err(ApiError::missing());
    }
    log(
        &mut tx,
        actor.id,
        if kind == "warehouses" { Some(id) } else { None },
        "UPDATE",
        kind,
        id,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({"id":id})))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Thresholds {
    minimum_stock: i64,
    target_stock: i64,
    maximum_stock: i64,
}
pub async fn thresholds(
    State(state): State<AppState>,
    actor: Actor,
    Path((warehouse, product)): Path<(Uuid, Uuid)>,
    Json(input): Json<Thresholds>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Administration)?;
    actor.manager()?;
    actor.scope(&state.pool, warehouse).await?;
    if input.minimum_stock < 0
        || input.minimum_stock > input.target_stock
        || input.target_stock > input.maximum_stock
        || input.maximum_stock > 1_000_000_000
    {
        return Err(ApiError::bad(
            "Yêu cầu 0 ≤ tối thiểu ≤ mục tiêu ≤ tối đa ≤ 1 tỷ",
        ));
    }
    let mut tx = state.pool.begin().await?;
    sqlx::query("INSERT INTO inventory(warehouse_id,product_id,minimum_stock,target_stock,maximum_stock) VALUES($1,$2,$3,$4,$5) ON CONFLICT(warehouse_id,product_id) DO UPDATE SET minimum_stock=$3,target_stock=$4,maximum_stock=$5,updated_at=now()")
        .bind(warehouse).bind(product).bind(input.minimum_stock).bind(input.target_stock).bind(input.maximum_stock).execute(&mut *tx).await?;
    log(
        &mut tx,
        actor.id,
        Some(warehouse),
        "THRESHOLDS",
        "inventory",
        product,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({"ok":true})))
}
