//! Scoped physical-storage reads and deterministic recommendations.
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
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Filter {
    pub warehouse_id: Option<Uuid>,
    pub zone_id: Option<Uuid>,
    pub aisle_id: Option<Uuid>,
    pub rack_id: Option<Uuid>,
    pub sku: Option<String>,
    pub search: Option<String>,
    pub state: Option<String>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}
impl Filter {
    async fn checked(&self, state: &AppState, actor: &Actor) -> Result<(Uuid, i64, i64)> {
        let warehouse = self
            .warehouse_id
            .ok_or_else(|| ApiError::bad("Chọn một kho cụ thể"))?;
        actor.scope(&state.pool, warehouse).await?;
        let page = self.page.unwrap_or(1);
        let size = self.page_size.unwrap_or(50);
        if !(1..=100000).contains(&page)
            || !(1..=100).contains(&size)
            || self
                .search
                .as_ref()
                .is_some_and(|s| s.chars().count() > 120)
            || self
                .sku
                .as_ref()
                .is_some_and(|s| s.is_empty() || s.chars().count() > 64)
            || self.state.as_ref().is_some_and(|s| {
                !["EMPTY", "PARTIAL", "NEAR_FULL", "FULL", "INACTIVE"].contains(&s.as_str())
            })
        {
            return Err(ApiError::bad("Bộ lọc vị trí không hợp lệ"));
        }
        let valid:bool=sqlx::query_scalar("SELECT ($2::uuid IS NULL OR EXISTS(SELECT 1 FROM warehouse_zones WHERE id=$2 AND warehouse_id=$1)) AND ($3::uuid IS NULL OR EXISTS(SELECT 1 FROM warehouse_aisles WHERE id=$3 AND warehouse_id=$1 AND ($2::uuid IS NULL OR zone_id=$2))) AND ($4::uuid IS NULL OR EXISTS(SELECT 1 FROM warehouse_racks r JOIN warehouse_aisles a ON a.id=r.aisle_id WHERE r.id=$4 AND r.warehouse_id=$1 AND ($3::uuid IS NULL OR r.aisle_id=$3) AND ($2::uuid IS NULL OR a.zone_id=$2))) AND ($5::text IS NULL OR EXISTS(SELECT 1 FROM products WHERE sku=$5))").bind(warehouse).bind(self.zone_id).bind(self.aisle_id).bind(self.rack_id).bind(&self.sku).fetch_one(&state.pool).await?;
        if !valid {
            return Err(ApiError::bad(
                "Khu, dãy, kệ hoặc mã hàng không thuộc bộ lọc đã chọn",
            ));
        }
        Ok((warehouse, size, (page - 1) * size))
    }
}

pub async fn list(
    State(state): State<AppState>,
    actor: Actor,
    Query(q): Query<Filter>,
) -> Result<Json<Value>> {
    let (warehouse, size, offset) = q.checked(&state, &actor).await?;
    let result:Value=sqlx::query_scalar("WITH selected AS (SELECT c.*,z.code zone_code,a.number aisle_number,r.number rack_number,CASE WHEN $5::text IS NULL THEN NULL ELSE coalesce((SELECT i.quantity FROM inventory_locations i JOIN products p ON p.id=i.product_id WHERE i.location_id=c.id AND p.sku=$5),0) END sku_quantity FROM location_capacity c JOIN warehouse_racks r ON r.id=c.rack_id JOIN warehouse_aisles a ON a.id=r.aisle_id JOIN warehouse_zones z ON z.id=a.zone_id WHERE c.warehouse_id=$1 AND ($2::uuid IS NULL OR z.id=$2) AND ($3::uuid IS NULL OR a.id=$3) AND ($4::uuid IS NULL OR r.id=$4) AND ($5::text IS NULL OR EXISTS(SELECT 1 FROM inventory_locations i JOIN products p ON p.id=i.product_id WHERE i.location_id=c.id AND p.sku=$5 AND i.quantity>0)) AND ($6='' OR c.code ILIKE '%'||$6||'%') AND ($7::text IS NULL OR c.occupancy_state=$7)) SELECT jsonb_build_object('items',coalesce((SELECT jsonb_agg(to_jsonb(p) ORDER BY code) FROM (SELECT * FROM selected ORDER BY code LIMIT $8 OFFSET $9) p),'[]'),'total',(SELECT count(*) FROM selected),'page',$10,'page_size',$8)").bind(warehouse).bind(q.zone_id).bind(q.aisle_id).bind(q.rack_id).bind(q.sku).bind(q.search.unwrap_or_default()).bind(q.state).bind(size).bind(offset).bind(q.page.unwrap_or(1)).fetch_one(&state.pool).await?;
    Ok(Json(result))
}

pub async fn layout(
    State(state): State<AppState>,
    actor: Actor,
    Query(q): Query<Filter>,
) -> Result<Json<Value>> {
    if q.sku.is_some() || q.search.is_some() || q.state.is_some() {
        return Err(ApiError::bad(
            "Sơ đồ chỉ lọc theo kho và hierarchy; tìm mã hàng/mã ô ở danh sách vị trí",
        ));
    }
    let (warehouse, _, _) = q.checked(&state, &actor).await?;
    let level = if q.rack_id.is_some() {
        "BIN"
    } else if q.aisle_id.is_some() {
        "RACK"
    } else if q.zone_id.is_some() {
        "AISLE"
    } else {
        "ZONE"
    };
    let data:Value=sqlx::query_scalar("WITH cells AS (SELECT c.*,z.id zid,z.code zcode,z.name zname,a.id aid,a.number anum,r.id rid,r.number rnum FROM location_capacity c JOIN warehouse_racks r ON r.id=c.rack_id JOIN warehouse_aisles a ON a.id=r.aisle_id JOIN warehouse_zones z ON z.id=a.zone_id WHERE c.warehouse_id=$1 AND ($2::uuid IS NULL OR z.id=$2) AND ($3::uuid IS NULL OR a.id=$3) AND ($4::uuid IS NULL OR r.id=$4)), groups AS (SELECT CASE $5 WHEN 'ZONE' THEN zid WHEN 'AISLE' THEN aid WHEN 'RACK' THEN rid ELSE id END id, CASE $5 WHEN 'ZONE' THEN zcode||' · '||zname WHEN 'AISLE' THEN 'Dãy '||lpad(anum::text,2,'0') WHEN 'RACK' THEN 'Kệ R'||lpad(rnum::text,2,'0') ELSE code END label, count(*) locations,count(*) FILTER(WHERE used_capacity>0) occupied,sum(used_capacity)::text used_capacity,sum(maximum_capacity::numeric)::text maximum_capacity,bool_and(effective_active) active FROM cells GROUP BY 1,2) SELECT jsonb_build_object('level',$5,'children',coalesce((SELECT jsonb_agg(to_jsonb(g) ORDER BY label) FROM groups g),'[]'),'cutover',(SELECT jsonb_build_object('ready',ready,'cutover_at',cutover_at,'scenario_version',scenario_version) FROM location_setup WHERE warehouse_id=$1))").bind(warehouse).bind(q.zone_id).bind(q.aisle_id).bind(q.rack_id).bind(level).fetch_one(&state.pool).await?;
    Ok(Json(data))
}

pub async fn detail(
    State(state): State<AppState>,
    actor: Actor,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>> {
    let warehouse: Uuid =
        sqlx::query_scalar("SELECT warehouse_id FROM warehouse_locations WHERE id=$1")
            .bind(id)
            .fetch_optional(&state.pool)
            .await?
            .ok_or_else(ApiError::missing)?;
    actor.scope(&state.pool, warehouse).await?;
    let data:Value=sqlx::query_scalar("SELECT to_jsonb(l)||jsonb_build_object('inventory',coalesce((SELECT jsonb_agg(to_jsonb(i)||jsonb_build_object('sku',p.sku,'name',p.name,'capacity_units_per_item',s.capacity_units_per_item,'preferred_zone',s.preferred_zone) ORDER BY p.sku) FROM inventory_locations i JOIN products p ON p.id=i.product_id JOIN product_storage_profiles s ON s.product_id=i.product_id WHERE i.location_id=l.id AND i.quantity>0),'[]'),'movements',coalesce((SELECT jsonb_agg(to_jsonb(m) ORDER BY event_sequence DESC) FROM (SELECT m.*,p.sku FROM location_movements m JOIN products p ON p.id=m.product_id WHERE m.location_id=l.id ORDER BY event_sequence DESC LIMIT 50) m),'[]'),'history_limit',50,'history_total',(SELECT count(*) FROM location_movements WHERE location_id=l.id)) FROM location_capacity l WHERE id=$1").bind(id).fetch_one(&state.pool).await?;
    Ok(Json(data))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapacityInput {
    maximum_capacity: Option<i64>,
    active: Option<bool>,
    access_priority: Option<i32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileInput {
    preferred_zone: String,
    storage_class: String,
    capacity_units_per_item: i64,
    fragile: bool,
    demand_group: String,
}
pub async fn profile(
    State(state): State<AppState>,
    _actor: Actor,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>> {
    let value:Value=sqlx::query_scalar("SELECT to_jsonb(s)||jsonb_build_object('sku',p.sku,'name',p.name) FROM product_storage_profiles s JOIN products p ON p.id=s.product_id WHERE product_id=$1").bind(id).fetch_optional(&state.pool).await?.ok_or_else(ApiError::missing)?;
    Ok(Json(value))
}
pub async fn save_profile(
    State(state): State<AppState>,
    actor: Actor,
    Path(id): Path<Uuid>,
    Json(input): Json<ProfileInput>,
) -> Result<Json<Value>> {
    actor.admin()?;
    if !["A", "B", "C", "D", "E", "F", "G", "H"].contains(&input.preferred_zone.as_str())
        || !["SMALL", "MEDIUM", "LARGE"].contains(&input.storage_class.as_str())
        || !(1..=1_000_000).contains(&input.capacity_units_per_item)
        || !["A", "B", "C"].contains(&input.demand_group.as_str())
    {
        return Err(ApiError::bad("Hồ sơ lưu trữ không hợp lệ"));
    }
    let mut tx = state.pool.begin().await?;
    sqlx::query("INSERT INTO product_storage_profiles(product_id,preferred_zone,storage_class,capacity_units_per_item,fragile,demand_group,scenario_version,synthetic) VALUES($1,$2,$3,$4,$5,$6,'manual-1.0.0',true) ON CONFLICT(product_id) DO UPDATE SET preferred_zone=excluded.preferred_zone,storage_class=excluded.storage_class,capacity_units_per_item=excluded.capacity_units_per_item,fragile=excluded.fragile,demand_group=excluded.demand_group,scenario_version=excluded.scenario_version,updated_at=now()").bind(id).bind(input.preferred_zone).bind(input.storage_class).bind(input.capacity_units_per_item).bind(input.fragile).bind(input.demand_group).execute(&mut *tx).await?;
    log(&mut tx, actor.id, None, "UPDATE", "storage_profile", id).await?;
    tx.commit().await?;
    Ok(Json(json!({"product_id":id})))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParentInput {
    active: bool,
    name: Option<String>,
}
pub async fn update_parent(
    State(state): State<AppState>,
    actor: Actor,
    Path((kind, id)): Path<(String, Uuid)>,
    Json(input): Json<ParentInput>,
) -> Result<Json<Value>> {
    actor.admin()?;
    if let Some(name) = &input.name {
        crate::master::text(name, 160)?;
        if kind != "zone" {
            return Err(ApiError::bad("Chỉ khu có tên hiển thị"));
        }
    }
    let (lookup, update) = match kind.as_str() {
        "zone" => (
            "SELECT warehouse_id FROM warehouse_zones WHERE id=$1",
            "UPDATE warehouse_zones SET active=$2,name=coalesce($3,name) WHERE id=$1",
        ),
        "aisle" => (
            "SELECT warehouse_id FROM warehouse_aisles WHERE id=$1",
            "UPDATE warehouse_aisles SET active=$2 WHERE id=$1 AND $3::text IS NULL",
        ),
        "rack" => (
            "SELECT warehouse_id FROM warehouse_racks WHERE id=$1",
            "UPDATE warehouse_racks SET active=$2 WHERE id=$1 AND $3::text IS NULL",
        ),
        _ => return Err(ApiError::missing()),
    };
    let mut tx = state.pool.begin().await?;
    let warehouse: Uuid = sqlx::query_scalar(lookup)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(ApiError::missing)?;
    actor.scope(&mut *tx, warehouse).await?;
    sqlx::query(update)
        .bind(id)
        .bind(input.active)
        .bind(input.name)
        .execute(&mut *tx)
        .await?;
    log(&mut tx, actor.id, Some(warehouse), "UPDATE", "layout", id).await?;
    tx.commit().await?;
    Ok(Json(json!({"id":id})))
}
pub async fn update(
    State(state): State<AppState>,
    actor: Actor,
    Path(id): Path<Uuid>,
    Json(input): Json<CapacityInput>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Administration)?;
    actor.manager()?;
    let warehouse: Uuid =
        sqlx::query_scalar("SELECT warehouse_id FROM warehouse_locations WHERE id=$1")
            .bind(id)
            .fetch_optional(&state.pool)
            .await?
            .ok_or_else(ApiError::missing)?;
    actor.scope(&state.pool, warehouse).await?;
    if actor.role != "ADMIN" && (input.active.is_some() || input.access_priority.is_some()) {
        return Err(ApiError::forbidden());
    }
    if input
        .maximum_capacity
        .is_some_and(|v| !(0..=1_000_000_000_000).contains(&v))
        || input
            .access_priority
            .is_some_and(|v| !(1..=1000).contains(&v))
        || (input.maximum_capacity.is_none()
            && input.active.is_none()
            && input.access_priority.is_none())
    {
        return Err(ApiError::bad("Sức chứa hoặc ưu tiên không hợp lệ"));
    }
    let mut tx = state.pool.begin().await?;
    sqlx::query("UPDATE warehouse_locations SET maximum_capacity=coalesce($2,maximum_capacity),active=coalesce($3,active),access_priority=coalesce($4,access_priority) WHERE id=$1").bind(id).bind(input.maximum_capacity).bind(input.active).bind(input.access_priority).execute(&mut *tx).await?;
    log(&mut tx, actor.id, Some(warehouse), "UPDATE", "location", id).await?;
    tx.commit().await?;
    Ok(Json(json!({"id":id})))
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum LayoutInput {
    Zone {
        warehouse_id: Uuid,
        code: String,
        name: String,
        preferred_category_id: Option<Uuid>,
    },
    Aisle {
        warehouse_id: Uuid,
        zone_id: Uuid,
        number: i16,
    },
    Rack {
        warehouse_id: Uuid,
        aisle_id: Uuid,
        number: i16,
    },
    Bin {
        warehouse_id: Uuid,
        rack_id: Uuid,
        tier: i16,
        bin: i16,
        maximum_capacity: i64,
    },
}
pub async fn create_layout(
    State(state): State<AppState>,
    actor: Actor,
    Json(input): Json<LayoutInput>,
) -> Result<Json<Value>> {
    actor.admin()?;
    let id = Uuid::new_v4();
    let mut tx = state.pool.begin().await?;
    let warehouse = match input {
        LayoutInput::Zone {
            warehouse_id,
            code,
            name,
            preferred_category_id,
        } => {
            if code.len() != 1
                || !matches!(code.as_str(), "A" | "B" | "C" | "D" | "E" | "F" | "G" | "H")
            {
                return Err(ApiError::bad("Mã khu từ A đến H"));
            }
            crate::master::text(&name, 160)?;
            sqlx::query("INSERT INTO warehouse_zones(id,warehouse_id,code,name,preferred_category_id) VALUES($1,$2,$3,$4,$5)").bind(id).bind(warehouse_id).bind(code).bind(name).bind(preferred_category_id).execute(&mut *tx).await?;
            warehouse_id
        }
        LayoutInput::Aisle {
            warehouse_id,
            zone_id,
            number,
        } => {
            sqlx::query(
                "INSERT INTO warehouse_aisles(id,warehouse_id,zone_id,number) VALUES($1,$2,$3,$4)",
            )
            .bind(id)
            .bind(warehouse_id)
            .bind(zone_id)
            .bind(number)
            .execute(&mut *tx)
            .await?;
            warehouse_id
        }
        LayoutInput::Rack {
            warehouse_id,
            aisle_id,
            number,
        } => {
            sqlx::query(
                "INSERT INTO warehouse_racks(id,warehouse_id,aisle_id,number) VALUES($1,$2,$3,$4)",
            )
            .bind(id)
            .bind(warehouse_id)
            .bind(aisle_id)
            .bind(number)
            .execute(&mut *tx)
            .await?;
            warehouse_id
        }
        LayoutInput::Bin {
            warehouse_id,
            rack_id,
            tier,
            bin,
            maximum_capacity,
        } => {
            let prefix:String=sqlx::query_scalar("SELECT w.code||'-'||z.code||'-'||lpad(a.number::text,2,'0')||'-R'||lpad(r.number::text,2,'0') FROM warehouse_racks r JOIN warehouse_aisles a ON a.id=r.aisle_id JOIN warehouse_zones z ON z.id=a.zone_id JOIN warehouses w ON w.id=r.warehouse_id WHERE r.id=$1 AND r.warehouse_id=$2").bind(rack_id).bind(warehouse_id).fetch_optional(&mut *tx).await?.ok_or_else(||ApiError::bad("Kệ không thuộc kho"))?;
            sqlx::query("INSERT INTO warehouse_locations(id,warehouse_id,rack_id,tier,bin,code,maximum_capacity) VALUES($1,$2,$3,$4,$5,$6,$7)").bind(id).bind(warehouse_id).bind(rack_id).bind(tier).bind(bin).bind(format!("{prefix}-T{tier:02}-B{bin:02}")).bind(maximum_capacity).execute(&mut *tx).await?;
            warehouse_id
        }
    };
    actor.scope(&state.pool, warehouse).await?;
    log(&mut tx, actor.id, Some(warehouse), "CREATE", "layout", id).await?;
    tx.commit().await?;
    Ok(Json(json!({"id":id})))
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RecommendationInput {
    pub warehouse_id: Uuid,
    pub sku: String,
    pub quantity: i64,
    pub kind: String,
}
pub async fn recommend(
    state: &AppState,
    actor: &Actor,
    input: &RecommendationInput,
) -> Result<Value> {
    actor.scope(&state.pool, input.warehouse_id).await?;
    if !(1..=1_000_000_000).contains(&input.quantity)
        || !["IN", "OUT"].contains(&input.kind.as_str())
        || input.sku.is_empty()
        || input.sku.len() > 64
    {
        return Err(ApiError::bad(
            "Loại, mã hàng hoặc số lượng đề xuất không hợp lệ",
        ));
    }
    let profile:Option<(Uuid,String,String,i64,bool,String)>=sqlx::query_as("SELECT p.id,s.preferred_zone,s.storage_class,s.capacity_units_per_item,s.fragile,s.demand_group FROM products p JOIN product_storage_profiles s ON s.product_id=p.id WHERE p.sku=$1 AND p.active").bind(&input.sku).fetch_optional(&state.pool).await?;
    let (product, zone, class, units, fragile, demand) = profile
        .ok_or_else(|| ApiError::bad("Mã hàng chưa có hồ sơ lưu trữ hoặc đã ngừng hoạt động"))?;
    let ready: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM location_setup WHERE warehouse_id=$1 AND ready)",
    )
    .bind(input.warehouse_id)
    .fetch_one(&state.pool)
    .await?;
    if !ready {
        return Err(ApiError::conflict(
            "Kho chưa hoàn tất phân bổ vị trí ban đầu",
        ));
    }
    let candidates:Vec<(Uuid,String,i64,i64,bool,i32)>=sqlx::query_as("SELECT c.id,c.code,CASE WHEN $2='OUT' THEN coalesce(i.quantity,0) ELSE floor(c.remaining_capacity/$3)::bigint END available,coalesce(i.quantity,0),z.code=$4,c.access_priority FROM location_capacity c JOIN warehouse_racks r ON r.id=c.rack_id JOIN warehouse_aisles a ON a.id=r.aisle_id JOIN warehouse_zones z ON z.id=a.zone_id LEFT JOIN inventory_locations i ON i.location_id=c.id AND i.product_id=$5 WHERE c.warehouse_id=$1 AND c.active AND r.active AND a.active AND z.active AND c.maximum_capacity>0 AND $6=ANY(c.allowed_storage_classes) AND (NOT $7 OR c.allows_fragile) AND CASE WHEN $2='OUT' THEN coalesce(i.quantity,0)>0 ELSE c.remaining_capacity>=$3 END ORDER BY CASE WHEN $2='IN' THEN CASE WHEN z.code=$4 THEN 0 ELSE 1 END ELSE 0 END,CASE WHEN $2='IN' AND coalesce(i.quantity,0)>0 THEN 0 ELSE 1 END,CASE WHEN $2='OUT' THEN coalesce(i.quantity,0) ELSE 0 END DESC,CASE WHEN $2='IN' AND $8='C' THEN -c.access_priority ELSE c.access_priority END,c.code").bind(input.warehouse_id).bind(&input.kind).bind(units).bind(zone).bind(product).bind(class).bind(fragile).bind(&demand).fetch_all(&state.pool).await?;
    let mut remaining = input.quantity;
    let mut allocations = Vec::new();
    for (id, code, available, existing, preferred, priority) in candidates {
        if remaining == 0 {
            break;
        }
        let take = remaining.min(available);
        if take <= 0 {
            continue;
        }
        allocations.push(json!({"location_id":id,"code":code,"quantity":take,"available_quantity":available,"existing_quantity":existing,"preferred_zone":preferred,"access_priority":priority,"warning":if preferred{Value::Null}else{json!("Ngoài khu ưu tiên; cần kiểm tra trước khi xác nhận")}}));
        remaining -= take;
    }
    Ok(
        json!({"kind":input.kind,"warehouse_id":input.warehouse_id,"product_id":product,"sku":input.sku,"requested_quantity":input.quantity,"can_fulfill":remaining==0,"shortfall":remaining,"allocations":allocations,"requires_confirmation":true,"reservation":false,"policy":if input.kind=="IN"{"PREFERRED_ZONE_EXISTING_SKU_ACCESS_STABLE_CODE_V1"}else{"MINIMUM_BINS_QUANTITY_DESC_ACCESS_STABLE_CODE_V1"},"lot_fifo_fefo":false}),
    )
}
pub async fn recommendations(
    State(state): State<AppState>,
    actor: Actor,
    Query(input): Query<RecommendationInput>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Prepare)?;
    Ok(Json(recommend(&state, &actor, &input).await?))
}

pub async fn utilization(
    State(state): State<AppState>,
    actor: Actor,
    Query(q): Query<Filter>,
) -> Result<Json<Value>> {
    if q.sku.is_some()
        || q.search.is_some()
        || q.state.is_some()
        || q.zone_id.is_some()
        || q.aisle_id.is_some()
        || q.rack_id.is_some()
    {
        return Err(ApiError::bad(
            "Tổng hợp sức chứa áp dụng cho một kho; các khu được trả thành từng nhóm",
        ));
    }
    let (warehouse, _, _) = q.checked(&state, &actor).await?;
    let value:Value=sqlx::query_scalar("WITH cells AS (SELECT c.*,z.code zone,z.preferred_category_id FROM location_capacity c JOIN warehouse_racks r ON r.id=c.rack_id JOIN warehouse_aisles a ON a.id=r.aisle_id JOIN warehouse_zones z ON z.id=a.zone_id WHERE c.warehouse_id=$1),frag AS (SELECT product_id,count(*) bins FROM inventory_locations WHERE warehouse_id=$1 AND quantity>0 GROUP BY product_id) SELECT jsonb_build_object('metrics',(SELECT jsonb_build_object('locations',count(*),'active',count(*) FILTER(WHERE effective_active),'occupied',count(*) FILTER(WHERE used_capacity>0),'empty',count(*) FILTER(WHERE effective_active AND used_capacity=0),'near_full',count(*) FILTER(WHERE occupancy_state='NEAR_FULL'),'full',count(*) FILTER(WHERE occupancy_state='FULL'),'maximum_capacity',sum(maximum_capacity::numeric)::text,'used_capacity',sum(used_capacity)::text,'available_capacity',coalesce(sum(remaining_capacity) FILTER(WHERE effective_active),0)::text,'occupancy_percent',round(100.0*count(*) FILTER(WHERE used_capacity>0)/nullif(count(*) FILTER(WHERE effective_active),0),6),'utilization_percent',round(100*sum(used_capacity)/nullif(sum(maximum_capacity::numeric),0),6),'fragmented_skus',(SELECT count(*) FROM frag WHERE bins>1),'placement_warnings',(SELECT count(*) FROM inventory_locations i JOIN products p ON p.id=i.product_id JOIN cells c ON c.id=i.location_id WHERE i.quantity>0 AND p.category_id IS DISTINCT FROM c.preferred_category_id)) FROM cells),'zones',(SELECT jsonb_agg(to_jsonb(z) ORDER BY zone) FROM (SELECT zone,count(*) locations,count(*) FILTER(WHERE used_capacity>0) occupied,sum(used_capacity)::text used_capacity,sum(maximum_capacity::numeric)::text maximum_capacity FROM cells GROUP BY zone) z),'states',(SELECT jsonb_agg(to_jsonb(s) ORDER BY state) FROM (SELECT occupancy_state state,count(*) locations FROM cells GROUP BY occupancy_state) s),'fragmented',(SELECT coalesce(jsonb_agg(to_jsonb(f) ORDER BY bins DESC,sku),'[]') FROM (SELECT p.sku,p.name,f.bins FROM frag f JOIN products p ON p.id=f.product_id WHERE bins>1 ORDER BY bins DESC,p.sku LIMIT 20) f),'category_placement',(SELECT coalesce(jsonb_agg(to_jsonb(s) ORDER BY category),'[]') FROM (SELECT cat.name category,sum(i.quantity::numeric)::text quantity,coalesce(sum(i.quantity::numeric) FILTER(WHERE p.category_id=c.preferred_category_id),0)::text preferred_quantity,coalesce(sum(i.quantity::numeric) FILTER(WHERE p.category_id IS DISTINCT FROM c.preferred_category_id),0)::text overflow_quantity FROM inventory_locations i JOIN products p ON p.id=i.product_id JOIN categories cat ON cat.id=p.category_id JOIN cells c ON c.id=i.location_id WHERE i.quantity>0 GROUP BY cat.id) s),'cutover',(SELECT cutover_at FROM location_setup WHERE warehouse_id=$1),'history_basis','PHYSICAL_EVENTS_SINCE_CUTOVER_ONLY')").bind(warehouse).fetch_one(&state.pool).await?;
    Ok(Json(value))
}

type OptimizationCandidate = (
    Uuid,
    Uuid,
    Uuid,
    String,
    String,
    String,
    i64,
    i64,
    i64,
    i64,
    bool,
    bool,
    i32,
    i32,
);

pub async fn optimization(
    State(state): State<AppState>,
    actor: Actor,
    Query(q): Query<Filter>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Prepare)?;
    if q.search.is_some()
        || q.state.is_some()
        || q.zone_id.is_some()
        || q.aisle_id.is_some()
        || q.rack_id.is_some()
    {
        return Err(ApiError::bad("Tối ưu chỉ nhận một kho và mã hàng tùy chọn"));
    }
    let (warehouse, _, _) = q.checked(&state, &actor).await?;
    let candidates:Vec<OptimizationCandidate>=sqlx::query_as(include_str!("location_optimization.sql")).bind(warehouse).bind(q.sku).fetch_all(&state.pool).await?;
    let mut remaining = std::collections::HashMap::new();
    let mut touched = std::collections::HashSet::new();
    let mut moves = Vec::new();
    for (
        product,
        source,
        destination,
        sku,
        source_code,
        destination_code,
        quantity,
        units,
        free,
        existing,
        source_preferred,
        destination_preferred,
        source_access,
        destination_access,
    ) in candidates
    {
        if moves.len() == 20 {
            break;
        }
        // A conservative combined proposal never reuses a source/destination bin.
        if touched.contains(&source) || touched.contains(&destination) {
            continue;
        }
        let free = remaining.entry(destination).or_insert(free);
        let used = quantity
            .checked_mul(units)
            .ok_or_else(|| ApiError::bad("Capacity arithmetic overflow"))?;
        if *free < used {
            continue;
        }
        *free -= used;
        touched.insert(source);
        touched.insert(destination);
        moves.push(json!({"product_id":product,"sku":sku,"source_location_id":source,"source_code":source_code,"destination_location_id":destination,"destination_code":destination_code,"quantity":quantity,"capacity_units":used,"destination_remaining_after":free,"bins_reduced":if existing>0{1}else{0},"preferred_zone_improved":!source_preferred && destination_preferred,"access_priority_before":source_access,"access_priority_after":destination_access,"reason":if existing>0{"CONSOLIDATE_SAME_SKU"}else if !source_preferred && destination_preferred{"PREFERRED_ZONE"}else{"FAST_MOVER_ACCESS"}}));
    }
    Ok(Json(
        json!({"recommendations":moves,"limit":20,"candidate_limit":2000,"policy":"CONSERVATIVE_DISJOINT_BINS_CONSOLIDATION_PLACEMENT_ACCESS_V1","requires_confirmation":true,"mutated":false,"reservation":false,"prediction":false,"revalidate_at_approval":true}),
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HistoryQuery {
    warehouse_id: Uuid,
    start: chrono::NaiveDate,
    end: chrono::NaiveDate,
    granularity: Option<String>,
}
pub async fn movements(
    State(state): State<AppState>,
    actor: Actor,
    Query(q): Query<HistoryQuery>,
) -> Result<Json<Value>> {
    actor.scope(&state.pool, q.warehouse_id).await?;
    let granularity = q.granularity.unwrap_or_else(|| "day".into());
    if q.start > q.end
        || (q.end - q.start).num_days() > 1096
        || !["day", "week", "month", "quarter", "year"].contains(&granularity.as_str())
    {
        return Err(ApiError::bad("Kỳ biến động vị trí không hợp lệ"));
    }
    let value:Value=sqlx::query_scalar("WITH events AS (SELECT date_trunc($4,m.occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date bucket,m.reason,m.quantity_delta,t.transfer_id FROM location_movements m LEFT JOIN location_transfer_items t ON t.id=m.transfer_item_id WHERE m.warehouse_id=$1 AND m.occurred_at>=$2::date::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' AND m.occurred_at<($3::date+1)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh'), buckets AS (SELECT bucket,sum(quantity_delta::numeric) FILTER(WHERE reason='IN') inbound,-sum(quantity_delta::numeric) FILTER(WHERE reason='OUT') outbound,sum(quantity_delta::numeric) FILTER(WHERE reason='TRANSFER_IN') transferred,count(*) FILTER(WHERE reason='TRANSFER_IN') transfer_lines,count(DISTINCT transfer_id) FILTER(WHERE reason='TRANSFER_IN') transfer_documents,sum(quantity_delta::numeric) FILTER(WHERE reason='OPENING') opening FROM events GROUP BY bucket) SELECT jsonb_build_object('buckets',coalesce((SELECT jsonb_agg(to_jsonb(b) ORDER BY bucket) FROM buckets b),'[]'),'coverage_start',(SELECT cutover_at FROM location_setup WHERE warehouse_id=$1),'basis','PHYSICAL_EVENT_TIME_NOT_BUSINESS_DATE','granularity',$4,'historical_occupancy_available',false)").bind(q.warehouse_id).bind(q.start).bind(q.end).bind(granularity).fetch_one(&state.pool).await?;
    Ok(Json(value))
}

pub async fn warehouse_utilization(
    State(state): State<AppState>,
    actor: Actor,
) -> Result<Json<Value>> {
    let value:Value=sqlx::query_scalar("SELECT jsonb_build_object('warehouses',coalesce(jsonb_agg(to_jsonb(s) ORDER BY code),'[]')) FROM (SELECT w.id,w.code,w.name,count(c.id) locations,coalesce(sum(c.used_capacity),0)::text used_capacity,coalesce(sum(c.maximum_capacity::numeric),0)::text maximum_capacity,round(100*coalesce(sum(c.used_capacity),0)/nullif(sum(c.maximum_capacity::numeric),0),6) utilization_percent FROM warehouses w LEFT JOIN location_capacity c ON c.warehouse_id=w.id WHERE $1 OR EXISTS(SELECT 1 FROM user_warehouses uw WHERE uw.user_id=$2 AND uw.warehouse_id=w.id) GROUP BY w.id) s").bind(actor.role=="ADMIN").bind(actor.id).fetch_one(&state.pool).await?;
    Ok(Json(value))
}
