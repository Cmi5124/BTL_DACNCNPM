//! Explicit business mutations; none of these functions are Agent tools.
use crate::{
    AppState,
    auth::Actor,
    error::{ApiError, Result},
    master::log,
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
pub struct Allocation {
    pub location_id: Uuid,
    pub quantity: i64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemAllocation {
    pub item_id: Uuid,
    pub allocations: Vec<Allocation>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AllocationInput {
    pub items: Vec<ItemAllocation>,
}
pub async fn allocations(
    State(state): State<AppState>,
    actor: Actor,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>> {
    crate::transactions::check_stock_read(&state, &actor, id).await?;
    let value:Value=sqlx::query_scalar("SELECT jsonb_build_object('id',t.id,'warehouse_id',t.warehouse_id,'kind',t.kind,'status',t.status,'created_by',t.created_by,'ready',EXISTS(SELECT 1 FROM location_setup s WHERE s.warehouse_id=t.warehouse_id AND s.ready),'items',coalesce((SELECT jsonb_agg(jsonb_build_object('id',i.id,'product_id',i.product_id,'sku',p.sku,'name',p.name,'quantity',i.quantity,'allocations',coalesce((SELECT jsonb_agg(jsonb_build_object('location_id',a.location_id,'code',l.code,'quantity',a.quantity) ORDER BY l.code) FROM transaction_item_allocations a JOIN warehouse_locations l ON l.id=a.location_id WHERE a.item_id=i.id),'[]')) ORDER BY p.sku) FROM stock_transaction_items i JOIN products p ON p.id=i.product_id WHERE i.transaction_id=t.id),'[]')) FROM stock_transactions t WHERE id=$1").bind(id).fetch_one(&state.pool).await?;
    Ok(Json(value))
}
pub async fn save_allocations(
    State(state): State<AppState>,
    actor: Actor,
    Path(id): Path<Uuid>,
    Json(input): Json<AllocationInput>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Prepare)?;
    if input.items.is_empty()
        || input.items.len() > 100
        || input
            .items
            .iter()
            .map(|i| i.allocations.len())
            .sum::<usize>()
            > 500
    {
        return Err(ApiError::bad("Phân bổ tối đa 100 dòng hàng / 500 ô"));
    }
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
    if !["DRAFT", "PENDING"].contains(&status.as_str()) {
        return Err(ApiError::conflict("Chỉ phân bổ phiếu chưa duyệt"));
    }
    let actual: Vec<(Uuid, Uuid, i64)> = sqlx::query_as(
        "SELECT id,product_id,quantity FROM stock_transaction_items WHERE transaction_id=$1",
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;
    if actual.len() != input.items.len() {
        return Err(ApiError::bad("Cần phân bổ đủ từng dòng hàng"));
    }
    let mut seen = std::collections::HashSet::new();
    for item in &input.items {
        let Some((_, _, quantity)) = actual.iter().find(|i| i.0 == item.item_id) else {
            return Err(ApiError::bad("Dòng hàng không thuộc phiếu"));
        };
        let mut locations = std::collections::HashSet::new();
        let mut total = 0_i64;
        if !seen.insert(item.item_id) || item.allocations.is_empty() {
            return Err(ApiError::bad("Dòng hàng lặp hoặc chưa phân bổ"));
        }
        for a in &item.allocations {
            if !(1..=1_000_000_000).contains(&a.quantity) || !locations.insert(a.location_id) {
                return Err(ApiError::bad("Số lượng hoặc ô phân bổ không hợp lệ"));
            }
            total = total
                .checked_add(a.quantity)
                .ok_or_else(|| ApiError::bad("Tổng phân bổ vượt giới hạn"))?;
            let valid:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM warehouse_locations l JOIN warehouse_racks r ON r.id=l.rack_id JOIN warehouse_aisles a ON a.id=r.aisle_id JOIN warehouse_zones z ON z.id=a.zone_id WHERE l.id=$1 AND l.warehouse_id=$2 AND l.active AND r.active AND a.active AND z.active)").bind(a.location_id).bind(warehouse).fetch_one(&mut *tx).await?;
            if !valid {
                return Err(ApiError::bad(
                    "Ô không hoạt động hoặc không thuộc kho của phiếu",
                ));
            }
        }
        if total != *quantity {
            return Err(ApiError::bad("Tổng phân bổ phải bằng số lượng dòng hàng"));
        }
    }
    sqlx::query("DELETE FROM transaction_item_allocations WHERE item_id IN (SELECT id FROM stock_transaction_items WHERE transaction_id=$1)").bind(id).execute(&mut *tx).await?;
    for item in input.items {
        let product = actual
            .iter()
            .find(|i| i.0 == item.item_id)
            .expect("validated item")
            .1;
        for a in item.allocations {
            sqlx::query("INSERT INTO transaction_item_allocations(item_id,warehouse_id,product_id,location_id,quantity) VALUES($1,$2,$3,$4,$5)").bind(item.item_id).bind(warehouse).bind(product).bind(a.location_id).bind(a.quantity).execute(&mut *tx).await?;
        }
    }
    log(
        &mut tx,
        actor.id,
        Some(warehouse),
        "ALLOCATE",
        "transaction",
        id,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(
        json!({"id":id,"saved":true,"reservation":false,"revalidated_at_approval":true}),
    ))
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferItem {
    product_id: Uuid,
    source_location_id: Uuid,
    destination_location_id: Uuid,
    quantity: i64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferInput {
    warehouse_id: Uuid,
    notes: String,
    items: Vec<TransferItem>,
}
impl TransferInput {
    fn validate(&self) -> Result<()> {
        let mut seen = std::collections::HashSet::new();
        if self.notes.chars().count() > 2000
            || self.items.is_empty()
            || self.items.len() > 100
            || self.items.iter().any(|i| {
                i.source_location_id == i.destination_location_id
                    || !(1..=1_000_000_000).contains(&i.quantity)
                    || !seen.insert((
                        i.product_id,
                        i.source_location_id,
                        i.destination_location_id,
                    ))
            })
        {
            return Err(ApiError::bad(
                "Thông tin di chuyển không hợp lệ hoặc trùng dòng",
            ));
        }
        Ok(())
    }
}
async fn transfer_items(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    id: Uuid,
    warehouse: Uuid,
    items: Vec<TransferItem>,
) -> Result<()> {
    for i in items {
        sqlx::query("INSERT INTO location_transfer_items(transfer_id,warehouse_id,product_id,source_location_id,destination_location_id,quantity) VALUES($1,$2,$3,$4,$5,$6)").bind(id).bind(warehouse).bind(i.product_id).bind(i.source_location_id).bind(i.destination_location_id).bind(i.quantity).execute(&mut **tx).await?;
    }
    Ok(())
}
pub async fn create_transfer(
    State(state): State<AppState>,
    actor: Actor,
    Json(input): Json<TransferInput>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Prepare)?;
    input.validate()?;
    actor.scope(&state.pool, input.warehouse_id).await?;
    let ready:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM location_setup s JOIN warehouses w ON w.id=s.warehouse_id WHERE s.warehouse_id=$1 AND s.ready AND w.active)").bind(input.warehouse_id).fetch_one(&state.pool).await?;
    if !ready {
        return Err(ApiError::conflict("Kho chưa sẵn sàng thao tác vị trí"));
    }
    let id = Uuid::new_v4();
    let mut tx = state.pool.begin().await?;
    sqlx::query("INSERT INTO location_transfers(id,code,warehouse_id,created_by,notes) VALUES($1,$2,$3,$4,$5)").bind(id).bind(format!("LT-{}",id.simple())).bind(input.warehouse_id).bind(actor.id).bind(input.notes).execute(&mut *tx).await?;
    transfer_items(&mut tx, id, input.warehouse_id, input.items).await?;
    log(
        &mut tx,
        actor.id,
        Some(input.warehouse_id),
        "CREATE",
        "location_transfer",
        id,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({"id":id,"status":"DRAFT"})))
}
pub async fn edit_transfer(
    State(state): State<AppState>,
    actor: Actor,
    Path(id): Path<Uuid>,
    Json(input): Json<TransferInput>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Prepare)?;
    input.validate()?;
    let mut tx = state.pool.begin().await?;
    let (warehouse, creator, status): (Uuid, Uuid, String) = sqlx::query_as(
        "SELECT warehouse_id,created_by,status FROM location_transfers WHERE id=$1 FOR UPDATE",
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
        return Err(ApiError::conflict("Chỉ sửa bản nháp cùng kho"));
    }
    sqlx::query("DELETE FROM location_transfer_items WHERE transfer_id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    transfer_items(&mut tx, id, warehouse, input.items).await?;
    sqlx::query("UPDATE location_transfers SET notes=$2,updated_at=now() WHERE id=$1")
        .bind(id)
        .bind(input.notes)
        .execute(&mut *tx)
        .await?;
    log(
        &mut tx,
        actor.id,
        Some(warehouse),
        "EDIT",
        "location_transfer",
        id,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({"id":id})))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentFilter {
    warehouse_id: Uuid,
    page: Option<i64>,
    status: Option<String>,
}
pub async fn transfers(
    State(state): State<AppState>,
    actor: Actor,
    Query(q): Query<DocumentFilter>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Operations)?;
    actor.scope(&state.pool, q.warehouse_id).await?;
    let page = q.page.unwrap_or(1);
    if !(1..=100000).contains(&page)
        || q.status
            .as_ref()
            .is_some_and(|s| !["DRAFT", "PENDING", "POSTED", "CANCELLED"].contains(&s.as_str()))
    {
        return Err(ApiError::bad("Bộ lọc phiếu di chuyển không hợp lệ"));
    }
    let value:Value=sqlx::query_scalar("WITH selected AS (SELECT t.* FROM location_transfers t WHERE warehouse_id=$1 AND ($5::uuid IS NULL OR t.created_by=$5) AND ($2::text IS NULL OR status=$2)) SELECT jsonb_build_object('items',coalesce((SELECT jsonb_agg(to_jsonb(p) ORDER BY created_at DESC,id) FROM (SELECT t.*,coalesce((SELECT jsonb_agg(to_jsonb(i)||jsonb_build_object('sku',p.sku,'source_code',s.code,'destination_code',d.code) ORDER BY i.id) FROM location_transfer_items i JOIN products p ON p.id=i.product_id JOIN warehouse_locations s ON s.id=i.source_location_id JOIN warehouse_locations d ON d.id=i.destination_location_id WHERE i.transfer_id=t.id),'[]') items FROM selected t ORDER BY created_at DESC,id LIMIT 25 OFFSET $3) p),'[]'),'total',(SELECT count(*) FROM selected),'page',$4,'page_size',25)").bind(q.warehouse_id).bind(q.status).bind((page-1)*25).bind(page)
        .bind(crate::analytics::own_documents(&state, &actor).then_some(actor.id))
        .fetch_one(&state.pool).await?;
    Ok(Json(value))
}
pub async fn transition_transfer(
    State(state): State<AppState>,
    actor: Actor,
    Path((id, action)): Path<(Uuid, String)>,
) -> Result<Json<Value>> {
    if !["submit", "cancel", "post"].contains(&action.as_str()) {
        return Err(ApiError::missing());
    }
    actor.document_action(&state, &action)?;
    if action == "post" {
        actor.manager()?;
    }
    let mut tx = state.pool.begin().await?;
    let (warehouse, creator, status): (Uuid, Uuid, String) = sqlx::query_as(
        "SELECT warehouse_id,created_by,status FROM location_transfers WHERE id=$1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(ApiError::missing)?;
    actor.scope(&mut *tx, warehouse).await?;
    if actor.role == "STAFF" && creator != actor.id {
        return Err(ApiError::forbidden());
    }
    let next = match action.as_str() {
        "submit" if status == "DRAFT" => "PENDING",
        "cancel" if status == "PENDING" || (state.web_auth.is_none() && status == "DRAFT") => "CANCELLED",
        "post" if ["PENDING", "POSTED"].contains(&status.as_str()) => "POSTED",
        _ => {
            return Err(ApiError::conflict(
                "Trạng thái phiếu không cho phép thao tác",
            ));
        }
    };
    if action == "post" {
        sqlx::query("SELECT post_location_transfer($1,$2)")
            .bind(id)
            .bind(actor.id)
            .execute(&mut *tx)
            .await?;
    } else {
        sqlx::query("UPDATE location_transfers SET status=$2,updated_at=now() WHERE id=$1")
            .bind(id)
            .bind(next)
            .execute(&mut *tx)
            .await?;
        log(
            &mut tx,
            actor.id,
            Some(warehouse),
            &action,
            "location_transfer",
            id,
        )
        .await?;
    }
    tx.commit().await?;
    Ok(Json(json!({"id":id,"status":next})))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Count {
    product_id: Uuid,
    counted_quantity: i64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StocktakeInput {
    location_id: Uuid,
    notes: String,
    counts: Vec<Count>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotInput {
    location_id: Uuid,
    notes: String,
}
pub async fn start_stocktake(
    State(state): State<AppState>,
    actor: Actor,
    Json(input): Json<SnapshotInput>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Prepare)?;
    if input.notes.chars().count() > 2000 {
        return Err(ApiError::bad("Ghi chú quá dài"));
    }
    let mut tx = state.pool.begin().await?;
    let warehouse: Uuid = sqlx::query_scalar(
        "SELECT warehouse_id FROM location_capacity WHERE id=$1 AND effective_active",
    )
    .bind(input.location_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(ApiError::missing)?;
    actor.scope(&mut *tx, warehouse).await?;
    sqlx::query("SELECT id FROM warehouse_locations WHERE id=$1 FOR NO KEY UPDATE")
        .bind(input.location_id)
        .execute(&mut *tx)
        .await?;
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO location_stocktakes(id,code,warehouse_id,location_id,created_by,notes,snapshot_versions) SELECT $1,$2,$3,$4,$5,$6,coalesce((SELECT jsonb_object_agg(product_id::text,version) FROM inventory_locations WHERE location_id=$4),'{}')").bind(id).bind(format!("ST-{}",id.simple())).bind(warehouse).bind(input.location_id).bind(actor.id).bind(input.notes).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO location_stocktake_items(stocktake_id,warehouse_id,location_id,product_id,expected_quantity,expected_version,counted_quantity,count_recorded) SELECT $1,warehouse_id,location_id,product_id,quantity,version,0,false FROM inventory_locations WHERE location_id=$2 AND quantity>0").bind(id).bind(input.location_id).execute(&mut *tx).await?;
    let items:Value=sqlx::query_scalar("SELECT coalesce(jsonb_agg(to_jsonb(s)||jsonb_build_object('sku',p.sku,'name',p.name) ORDER BY p.sku),'[]') FROM location_stocktake_items s JOIN products p ON p.id=s.product_id WHERE stocktake_id=$1").bind(id).fetch_one(&mut *tx).await?;
    log(
        &mut tx,
        actor.id,
        Some(warehouse),
        "SNAPSHOT",
        "location_stocktake",
        id,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(
        json!({"id":id,"location_id":input.location_id,"status":"DRAFT","items":items,"inventory_adjusted":false}),
    ))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountsInput {
    counts: Vec<Count>,
}
pub async fn save_counts(
    State(state): State<AppState>,
    actor: Actor,
    Path(id): Path<Uuid>,
    Json(input): Json<CountsInput>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Prepare)?;
    let mut seen = std::collections::HashSet::new();
    if input.counts.is_empty()
        || input.counts.len() > 500
        || input.counts.iter().any(|c| {
            !(0..=1_000_000_000_000).contains(&c.counted_quantity) || !seen.insert(c.product_id)
        })
    {
        return Err(ApiError::bad("Số đếm không hợp lệ hoặc trùng mã"));
    }
    let mut tx = state.pool.begin().await?;
    let (warehouse,location,creator,status,versions):(Uuid,Uuid,Uuid,String,Value)=sqlx::query_as("SELECT warehouse_id,location_id,created_by,status,snapshot_versions FROM location_stocktakes WHERE id=$1 FOR UPDATE").bind(id).fetch_optional(&mut *tx).await?.ok_or_else(ApiError::missing)?;
    actor.scope(&mut *tx, warehouse).await?;
    if actor.role == "STAFF" && creator != actor.id {
        return Err(ApiError::forbidden());
    }
    if status != "DRAFT" {
        return Err(ApiError::conflict("Chỉ ghi số đếm trên phiếu nháp"));
    }
    let missing:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM location_stocktake_items WHERE stocktake_id=$1 AND expected_quantity>0 AND NOT(product_id=ANY($2)))").bind(id).bind(seen.iter().copied().collect::<Vec<_>>()).fetch_one(&mut *tx).await?;
    if missing {
        return Err(ApiError::bad(
            "Cần ghi đủ số đếm cho mọi mã trong snapshot ban đầu",
        ));
    }
    for c in input.counts {
        let version = versions
            .get(c.product_id.to_string())
            .and_then(Value::as_i64)
            .unwrap_or(0);
        sqlx::query("INSERT INTO location_stocktake_items(stocktake_id,warehouse_id,location_id,product_id,expected_quantity,expected_version,counted_quantity,count_recorded) VALUES($1,$2,$3,$4,0,$5,$6,true) ON CONFLICT(stocktake_id,product_id) DO UPDATE SET counted_quantity=excluded.counted_quantity,count_recorded=true").bind(id).bind(warehouse).bind(location).bind(c.product_id).bind(version).bind(c.counted_quantity).execute(&mut *tx).await?;
    }
    log(
        &mut tx,
        actor.id,
        Some(warehouse),
        "COUNT",
        "location_stocktake",
        id,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(
        json!({"id":id,"status":"DRAFT","inventory_adjusted":false}),
    ))
}
pub async fn create_stocktake(
    State(state): State<AppState>,
    actor: Actor,
    Json(input): Json<StocktakeInput>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Prepare)?;
    let mut seen = std::collections::HashSet::new();
    if input.notes.chars().count() > 2000
        || input.counts.is_empty()
        || input.counts.len() > 500
        || input.counts.iter().any(|c| {
            !(0..=1_000_000_000_000).contains(&c.counted_quantity) || !seen.insert(c.product_id)
        })
    {
        return Err(ApiError::bad("Số kiểm kê không hợp lệ hoặc trùng mã"));
    }
    let mut tx = state.pool.begin().await?;
    let warehouse: Uuid = sqlx::query_scalar(
        "SELECT warehouse_id FROM warehouse_locations WHERE id=$1 AND active FOR NO KEY UPDATE",
    )
    .bind(input.location_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(ApiError::missing)?;
    actor.scope(&mut *tx, warehouse).await?;
    let missing:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM inventory_locations WHERE location_id=$1 AND quantity>0 AND NOT(product_id=ANY($2)))").bind(input.location_id).bind(seen.iter().copied().collect::<Vec<_>>()).fetch_one(&mut *tx).await?;
    if missing {
        return Err(ApiError::bad("Cần kiểm đếm tất cả mã đang có tại ô"));
    }
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO location_stocktakes(id,code,warehouse_id,location_id,created_by,notes,snapshot_versions) SELECT $1,$2,$3,$4,$5,$6,coalesce((SELECT jsonb_object_agg(product_id::text,version) FROM inventory_locations WHERE location_id=$4),'{}')").bind(id).bind(format!("ST-{}",id.simple())).bind(warehouse).bind(input.location_id).bind(actor.id).bind(input.notes).execute(&mut *tx).await?;
    for c in input.counts {
        let snapshot:Option<(i64,i64)>=sqlx::query_as("SELECT quantity,version FROM inventory_locations WHERE location_id=$1 AND product_id=$2").bind(input.location_id).bind(c.product_id).fetch_optional(&mut *tx).await?;
        let (expected, version) = snapshot.unwrap_or((0, 0));
        sqlx::query("INSERT INTO location_stocktake_items(stocktake_id,warehouse_id,location_id,product_id,expected_quantity,expected_version,counted_quantity) VALUES($1,$2,$3,$4,$5,$6,$7)").bind(id).bind(warehouse).bind(input.location_id).bind(c.product_id).bind(expected).bind(version).bind(c.counted_quantity).execute(&mut *tx).await?;
    }
    log(
        &mut tx,
        actor.id,
        Some(warehouse),
        "CREATE",
        "location_stocktake",
        id,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(
        json!({"id":id,"status":"DRAFT","inventory_adjusted":false}),
    ))
}
pub async fn stocktakes(
    State(state): State<AppState>,
    actor: Actor,
    Query(q): Query<DocumentFilter>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Operations)?;
    actor.scope(&state.pool, q.warehouse_id).await?;
    let page = q.page.unwrap_or(1);
    if !(1..=100000).contains(&page)
        || q.status
            .as_ref()
            .is_some_and(|s| !["DRAFT", "PENDING", "REVIEWED", "CANCELLED"].contains(&s.as_str()))
    {
        return Err(ApiError::bad("Bộ lọc kiểm kê không hợp lệ"));
    }
    let value:Value=sqlx::query_scalar("WITH selected AS (SELECT s.*,l.code location_code FROM location_stocktakes s JOIN warehouse_locations l ON l.id=s.location_id WHERE s.warehouse_id=$1 AND ($5::uuid IS NULL OR s.created_by=$5) AND ($2::text IS NULL OR s.status=$2)) SELECT jsonb_build_object('items',coalesce((SELECT jsonb_agg(to_jsonb(p) ORDER BY created_at DESC,id) FROM (SELECT s.*,coalesce((SELECT jsonb_agg(to_jsonb(i)||jsonb_build_object('difference',i.difference::text,'sku',p.sku) ORDER BY p.sku) FROM location_stocktake_items i JOIN products p ON p.id=i.product_id WHERE i.stocktake_id=s.id),'[]') items FROM selected s ORDER BY created_at DESC,id LIMIT 25 OFFSET $3) p),'[]'),'total',(SELECT count(*) FROM selected),'page',$4,'page_size',25,'inventory_adjusted',false)").bind(q.warehouse_id).bind(q.status).bind((page-1)*25).bind(page)
        .bind(crate::analytics::own_documents(&state, &actor).then_some(actor.id))
        .fetch_one(&state.pool).await?;
    Ok(Json(value))
}
pub async fn transition_stocktake(
    State(state): State<AppState>,
    actor: Actor,
    Path((id, action)): Path<(Uuid, String)>,
) -> Result<Json<Value>> {
    if !["submit", "cancel", "review"].contains(&action.as_str()) {
        return Err(ApiError::missing());
    }
    actor.document_action(&state, &action)?;
    if action == "review" {
        actor.manager()?;
    }
    let mut tx = state.pool.begin().await?;
    let (warehouse, creator, status): (Uuid, Uuid, String) = sqlx::query_as(
        "SELECT warehouse_id,created_by,status FROM location_stocktakes WHERE id=$1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(ApiError::missing)?;
    actor.scope(&mut *tx, warehouse).await?;
    if actor.role == "STAFF" && creator != actor.id {
        return Err(ApiError::forbidden());
    }
    let next = match action.as_str() {
        "submit" if status == "DRAFT" => "PENDING",
        "cancel" if status == "PENDING" || (state.web_auth.is_none() && status == "DRAFT") => "CANCELLED",
        "review" if ["PENDING", "REVIEWED"].contains(&status.as_str()) => "REVIEWED",
        _ => {
            return Err(ApiError::conflict(
                "Trạng thái kiểm kê không cho phép thao tác",
            ));
        }
    };
    if action == "review" {
        sqlx::query("SELECT review_location_stocktake($1,$2)")
            .bind(id)
            .bind(actor.id)
            .execute(&mut *tx)
            .await?;
    } else {
        sqlx::query("UPDATE location_stocktakes SET status=$2 WHERE id=$1")
            .bind(id)
            .bind(next)
            .execute(&mut *tx)
            .await?;
        log(
            &mut tx,
            actor.id,
            Some(warehouse),
            &action,
            "location_stocktake",
            id,
        )
        .await?;
    }
    tx.commit().await?;
    Ok(Json(
        json!({"id":id,"status":next,"inventory_adjusted":false,"resolution":"Chênh lệch được ghi nhận để xử lý riêng; không tự điều chỉnh tồn hoặc giá vốn"}),
    ))
}
