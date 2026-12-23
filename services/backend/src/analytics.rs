use crate::{
    AppState,
    auth::Actor,
    error::{ApiError, Result},
    master::ListQuery,
};
use axum::{
    Json,
    extract::{Query, State},
};
use chrono::NaiveDate;
use serde_json::{Value, json};

pub fn validate_query(q: &ListQuery) -> Result<(NaiveDate, NaiveDate)> {
    let start = q
        .start
        .unwrap_or(NaiveDate::from_ymd_opt(2026, 11, 1).expect("valid default date"));
    let end = q
        .end
        .unwrap_or(NaiveDate::from_ymd_opt(2026, 11, 30).expect("valid default date"));
    if end < start || end.signed_duration_since(start).num_days() > 3660 {
        return Err(ApiError::bad(
            "Khoảng thời gian không hợp lệ, tối đa 10 năm",
        ));
    }
    let granularity = q.granularity.as_deref().unwrap_or("day");
    if !["day", "week", "month", "quarter", "year"].contains(&granularity) {
        return Err(ApiError::bad("Chỉ hỗ trợ ngày, tuần ISO, tháng, quý hoặc năm"));
    }
    if q.sku.as_ref().is_some_and(|s| s.trim().is_empty() || s.chars().count()>64 || s.contains('\0')) {
        return Err(ApiError::bad("SKU phải có 1–64 ký tự"));
    }
    if q.kind
        .as_ref()
        .is_some_and(|s| !["IN", "OUT"].contains(&s.as_str()))
        || q.status
            .as_ref()
            .is_some_and(|s| !["LOW_STOCK", "OVERSTOCK", "NORMAL"].contains(&s.as_str()))
    {
        return Err(ApiError::bad("Bộ lọc không hợp lệ"));
    }
    Ok((start,end))
}

pub(crate) fn own_documents(state: &AppState, actor: &Actor) -> bool {
    state.web_auth.is_some() && actor.role == "STAFF"
}

pub async fn data(state: &AppState, actor: &Actor, q: &ListQuery) -> Result<Value> {
    if let Some(w) = q.warehouse_id { actor.scope(&state.pool,w).await?; }
    let (start,end)=validate_query(q)?;
    let granularity=q.granularity.as_deref().unwrap_or("day");
    let personal = own_documents(state, actor);
    let mut result: Value = sqlx::query_scalar(include_str!("analytics.sql"))
        .bind(actor.role == "ADMIN")
        .bind(actor.id)
        .bind(q.warehouse_id)
        .bind(q.category_id)
        .bind(start)
        .bind(end)
        .bind(&q.kind)
        .bind(&q.status)
        .bind(granularity)
        .bind(&q.sku)
        .bind(personal)
        .fetch_one(&state.pool)
        .await?;
    if personal {
        result["document_scope"] = json!("SELF");
        // An employee's net flows are not a warehouse balance.
        for key in ["opening_stock", "closing_stock"] {
            if let Some(metrics) = result["metrics"].as_object_mut() {
                metrics.remove(key);
            }
        }
        for key in ["timeline", "product_report"] {
            if let Some(rows) = result[key].as_array_mut() {
                for row in rows.iter_mut().filter_map(Value::as_object_mut) {
                    row.remove("opening_stock");
                    row.remove("closing_stock");
                }
            }
        }
    }
    Ok(result)
}

pub async fn reports(
    State(state): State<AppState>,
    actor: Actor,
    Query(q): Query<ListQuery>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Operations)?;
    let mut result = data(&state, &actor, &q).await?;
    if own_documents(&state, &actor) {
        // Operational stock is available separately. This view only reports personal work.
        if let Some(metrics) = result["metrics"].as_object_mut() {
            metrics.retain(|k, _| matches!(k.as_str(), "posted_count" | "inbound" | "outbound" | "pending_count"));
        }
        for key in ["inventory", "category_values", "warehouse_comparison"] {
            result[key] = json!([]);
        }
    }
    Ok(Json(result))
}
pub async fn dashboard(
    State(state): State<AppState>,
    actor: Actor,
    Query(q): Query<ListQuery>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Administration)?;
    Ok(Json(data(&state, &actor, &q).await?))
}
pub async fn inventory(
    State(state): State<AppState>,
    actor: Actor,
    Query(q): Query<ListQuery>,
) -> Result<Json<Value>> {
    let (limit, offset) = q.pagination()?;
    let mut result = data(&state, &actor, &q).await?;
    let rows = result["inventory"]
        .as_array_mut()
        .ok_or_else(|| ApiError::bad("Dữ liệu tồn kho không hợp lệ"))?;
    let search = q.search.unwrap_or_default().to_lowercase();
    let filtered = rows
        .iter()
        .filter(|r| {
            search.is_empty()
                || r["sku"]
                    .as_str()
                    .unwrap_or_default()
                    .to_lowercase()
                    .contains(&search)
                || r["name"]
                    .as_str()
                    .unwrap_or_default()
                    .to_lowercase()
                    .contains(&search)
        })
        .collect::<Vec<_>>();
    Ok(Json(
        json!({"items":filtered.iter().skip(offset as usize).take(limit as usize).collect::<Vec<_>>(),"total":filtered.len(),"page":q.page.unwrap_or(1),"page_size":limit}),
    ))
}
pub async fn audit(
    State(state): State<AppState>,
    actor: Actor,
    Query(q): Query<ListQuery>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Administration)?;
    actor.manager()?;
    let (limit, offset) = q.pagination()?;
    if let Some(w) = q.warehouse_id {
        actor.scope(&state.pool, w).await?
    }
    let mut result=sqlx::query_scalar::<_,Value>("WITH filtered AS (SELECT to_jsonb(a)||jsonb_build_object('actor_name',u.display_name) item,a.created_at,a.id FROM audit_logs a JOIN users u ON u.id=a.actor_id WHERE ($1 OR a.warehouse_id IN (SELECT warehouse_id FROM user_warehouses WHERE user_id=$2)) AND ($3::uuid IS NULL OR a.warehouse_id=$3) AND ($6='' OR a.action ILIKE '%'||$6||'%' OR a.entity_type ILIKE '%'||$6||'%' OR u.display_name ILIKE '%'||$6||'%')) SELECT jsonb_build_object('items',coalesce((SELECT jsonb_agg(item ORDER BY created_at DESC,id) FROM (SELECT * FROM filtered ORDER BY created_at DESC,id LIMIT $4 OFFSET $5) p),'[]'),'total',(SELECT count(*) FROM filtered))").bind(actor.role=="ADMIN").bind(actor.id).bind(q.warehouse_id).bind(limit).bind(offset).bind(q.search.unwrap_or_default()).fetch_one(&state.pool).await?;
    result["page"] = json!(q.page.unwrap_or(1));
    result["page_size"] = json!(limit);
    Ok(Json(result))
}
