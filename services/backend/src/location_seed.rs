//! Owner-operated, atomic opening allocation. No historical warehouse movement is invented.
use crate::error::{ApiError, Result};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

const RAW: &str = include_str!("../../../datasets/locations-v1.json");
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Zone {
    code: String,
    category: String,
    storage_class: String,
    units: i64,
    bin_capacity: i64,
    fragile: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    version: String,
    synthetic: bool,
    warehouses: Vec<String>,
    aisles_per_zone: i16,
    racks_per_aisle: i16,
    tiers_per_rack: i16,
    bins_per_tier: i16,
    near_full_percent: i32,
    opening_fill_percent: [i64; 2],
    zones: Vec<Zone>,
}
fn stable(key: &str) -> Uuid {
    Uuid::new_v5(
        &Uuid::NAMESPACE_OID,
        format!("techsupply-location:{key}").as_bytes(),
    )
}
fn scenario() -> Result<Scenario> {
    let c: Scenario =
        serde_json::from_str(RAW).map_err(|_| ApiError::bad("Invalid location scenario"))?;
    let codes = c
        .zones
        .iter()
        .map(|z| z.code.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    if c.version != "locations-1.0.0"
        || !c.synthetic
        || c.warehouses != ["WH001", "WH002"]
        || c.aisles_per_zone != 4
        || c.racks_per_aisle != 5
        || c.tiers_per_rack != 4
        || c.bins_per_tier != 4
        || c.near_full_percent != 80
        || c.opening_fill_percent != [35, 54]
        || codes != std::collections::BTreeSet::from(["A", "B", "C", "D", "E", "F", "G", "H"])
        || c.zones.len() != 8
        || c.zones.iter().any(|z| {
            !(1..=100).contains(&z.units)
                || z.bin_capacity < z.units
                || !["SMALL", "MEDIUM", "LARGE"].contains(&z.storage_class.as_str())
        })
    {
        return Err(ApiError::bad(
            "Location scenario violates the approved layout contract",
        ));
    }
    Ok(c)
}

pub async fn run(pool: &PgPool) -> Result<Value> {
    let database: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(pool)
        .await?;
    if !database.starts_with("ai_ims_location_v030_") {
        return Err(ApiError::bad(
            "Opening allocation currently requires the verified isolated v0.3 clone",
        ));
    }
    let config = scenario()?;
    let hash = format!("{:x}", Sha256::digest(RAW.as_bytes()));
    let mut tx = pool.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL SERIALIZABLE")
        .execute(&mut *tx)
        .await?;
    sqlx::query("SET LOCAL statement_timeout='120s'")
        .execute(&mut *tx)
        .await?;
    sqlx::query("SELECT pg_advisory_xact_lock(30305120)")
        .execute(&mut *tx)
        .await?;
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM location_setup")
        .fetch_one(&mut *tx)
        .await?;
    if count > 0 {
        let ready: bool = sqlx::query_scalar(
            "SELECT count(*)=2 AND bool_and(ready AND scenario_hash=$1) FROM location_setup",
        )
        .bind(&hash)
        .fetch_one(&mut *tx)
        .await?;
        if !ready {
            return Err(ApiError::conflict(
                "Existing location cutover differs or is incomplete",
            ));
        }
        return Ok(
            json!({"status":"ALREADY_COMPLETE","scenario_version":config.version,"scenario_hash":hash}),
        );
    }
    let existing: i64 = sqlx::query_scalar("SELECT count(*) FROM warehouse_locations")
        .fetch_one(&mut *tx)
        .await?;
    if existing != 0 {
        return Err(ApiError::conflict(
            "Opening seed requires an empty additive location layer",
        ));
    }
    let products: Vec<(Uuid,String,String,String)>=sqlx::query_as("SELECT p.id,p.sku,c.name,CASE WHEN rank() OVER(ORDER BY coalesce(o.quantity,0) DESC,p.sku)<=100 THEN 'A' WHEN rank() OVER(ORDER BY coalesce(o.quantity,0) DESC,p.sku)<=250 THEN 'B' ELSE 'C' END FROM products p JOIN categories c ON c.id=p.category_id LEFT JOIN (SELECT product_id,-sum(quantity_delta::numeric) quantity FROM stock_movements WHERE quantity_delta<0 GROUP BY product_id) o ON o.product_id=p.id ORDER BY p.sku").fetch_all(&mut *tx).await?;
    if products.len() != 500 {
        return Err(ApiError::conflict(
            "The approved opening scenario requires the preserved 500-SKU historical clone",
        ));
    }
    for (index, (product, _, category, demand)) in products.iter().enumerate() {
        let zone = config
            .zones
            .iter()
            .find(|z| z.category == *category)
            .ok_or_else(|| {
                ApiError::bad("Actual category does not match the versioned zone mapping")
            })?;
        sqlx::query("INSERT INTO product_storage_profiles(product_id,preferred_zone,storage_class,capacity_units_per_item,fragile,demand_group,synthetic,scenario_version) VALUES($1,$2,$3,$4,$5,$6,true,$7)").bind(product).bind(&zone.code).bind(&zone.storage_class).bind(zone.units+(index%2) as i64).bind(zone.fragile).bind(demand).bind(&config.version).execute(&mut *tx).await?;
    }
    let cutover = chrono::Utc::now();
    let mut allocated = 0_i64;
    for code in &config.warehouses {
        let warehouse: Uuid =
            sqlx::query_scalar("SELECT id FROM warehouses WHERE code=$1 AND active FOR UPDATE")
                .bind(code)
                .fetch_optional(&mut *tx)
                .await?
                .ok_or_else(|| ApiError::bad("Historical warehouse missing or inactive"))?;
        let balances: Vec<(Uuid,i64)>=sqlx::query_as("SELECT product_id,quantity FROM inventory WHERE warehouse_id=$1 ORDER BY product_id FOR UPDATE").bind(warehouse).fetch_all(&mut *tx).await?;
        let batch = Uuid::new_v4();
        sqlx::query("INSERT INTO location_setup(warehouse_id,scenario_version,scenario_hash,cutover_batch,cutover_at,near_full_percent) VALUES($1,$2,$3,$4,$5,$6)").bind(warehouse).bind(&config.version).bind(&hash).bind(batch).bind(cutover).bind(config.near_full_percent).execute(&mut *tx).await?;
        let mut bins = std::collections::BTreeMap::<String, Vec<(Uuid, i64)>>::new();
        for z in &config.zones {
            let category: Uuid = sqlx::query_scalar("SELECT id FROM categories WHERE name=$1")
                .bind(&z.category)
                .fetch_one(&mut *tx)
                .await?;
            let zid = stable(&format!("{code}-{}", z.code));
            sqlx::query("INSERT INTO warehouse_zones(id,warehouse_id,code,name,preferred_category_id) VALUES($1,$2,$3,$4,$5)").bind(zid).bind(warehouse).bind(&z.code).bind(format!("Khu {} · {}",z.code,z.category)).bind(category).execute(&mut *tx).await?;
            for a in 1..=config.aisles_per_zone {
                let aid = stable(&format!("{code}-{}-{a:02}", z.code));
                sqlx::query("INSERT INTO warehouse_aisles(id,warehouse_id,zone_id,number) VALUES($1,$2,$3,$4)").bind(aid).bind(warehouse).bind(zid).bind(a).execute(&mut *tx).await?;
                for r in 1..=config.racks_per_aisle {
                    let rid = stable(&format!("{code}-{}-{a:02}-R{r:02}", z.code));
                    sqlx::query("INSERT INTO warehouse_racks(id,warehouse_id,aisle_id,number) VALUES($1,$2,$3,$4)").bind(rid).bind(warehouse).bind(aid).bind(r).execute(&mut *tx).await?;
                    for t in 1..=config.tiers_per_rack {
                        for b in 1..=config.bins_per_tier {
                            let location_code =
                                format!("{code}-{}-{a:02}-R{r:02}-T{t:02}-B{b:02}", z.code);
                            let lid = stable(&location_code);
                            sqlx::query("INSERT INTO warehouse_locations(id,warehouse_id,rack_id,tier,bin,code,maximum_capacity,access_priority) VALUES($1,$2,$3,$4,$5,$6,$7,$8)").bind(lid).bind(warehouse).bind(rid).bind(t).bind(b).bind(location_code).bind(z.bin_capacity).bind(i32::from(a)*100+i32::from(r)*10+i32::from(t)).execute(&mut *tx).await?;
                            bins.entry(z.code.clone())
                                .or_default()
                                .push((lid, z.bin_capacity));
                        }
                    }
                }
            }
        }
        let mut cursors = std::collections::BTreeMap::<String, usize>::new();
        for (index, (product, quantity)) in balances.iter().enumerate() {
            if *quantity == 0 {
                continue;
            }
            let (zone,units):(String,i64)=sqlx::query_as("SELECT preferred_zone,capacity_units_per_item FROM product_storage_profiles WHERE product_id=$1").bind(product).fetch_one(&mut *tx).await?;
            let cursor = cursors.entry(zone.clone()).or_default();
            let candidates = bins
                .get(&zone)
                .ok_or_else(|| ApiError::bad("Missing preferred-zone layout"))?;
            let mut remaining = *quantity;
            while remaining > 0 {
                let (location, capacity) = candidates.get(*cursor).ok_or_else(|| {
                    ApiError::conflict(
                        "Opening capacity exhausted; no quantity or capacity was changed",
                    )
                })?;
                *cursor += 1;
                let fill = config.opening_fill_percent[0]
                    + (index
                        % ((config.opening_fill_percent[1] - config.opening_fill_percent[0] + 1)
                            as usize)) as i64;
                let take = remaining.min((capacity / units * fill / 100).max(1));
                sqlx::query("INSERT INTO inventory_locations(warehouse_id,location_id,product_id,quantity) VALUES($1,$2,$3,$4)").bind(warehouse).bind(location).bind(product).bind(take).execute(&mut *tx).await?;
                sqlx::query("INSERT INTO location_movements(warehouse_id,location_id,product_id,quantity_delta,balance_after,reason,cutover_batch,occurred_at) VALUES($1,$2,$3,$4,$4,'OPENING',$5,$6)").bind(warehouse).bind(location).bind(product).bind(take).bind(batch).bind(cutover).execute(&mut *tx).await?;
                remaining -= take;
                allocated += 1;
            }
        }
        sqlx::query("UPDATE location_setup SET ready=true WHERE warehouse_id=$1")
            .bind(warehouse)
            .execute(&mut *tx)
            .await?;
    }
    sqlx::query("SET CONSTRAINTS ALL IMMEDIATE")
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(
        json!({"status":"COMPLETE","scenario_version":config.version,"scenario_hash":hash,"cutover_at":cutover,"locations":5120,"opening_rows":allocated,"synthetic_capacity_units":true}),
    )
}
