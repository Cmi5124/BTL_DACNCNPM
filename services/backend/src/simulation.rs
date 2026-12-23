//! Read-only, discrete daily events for one SKU. The two runs share one snapshot.
use crate::{
    AppState,
    auth::Actor,
    error::{ApiError, Result},
};
use axum::{
    Json,
    extract::{Query, State},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    warehouse_id: Uuid,
    product_id: Uuid,
    days: i32,
    daily_out: i64,
    receipt: i64,
    receipt_day: i32,
    delay: i32,
    demand_pct: i64,
    donor_id: Option<Uuid>,
}
impl Plan {
    fn validate(&self) -> Result<()> {
        if !(1..=90).contains(&self.days)
            || !(1..=self.days).contains(&self.receipt_day)
            || !(0..=90).contains(&self.delay)
            || !(0..=500).contains(&self.demand_pct)
            || !(0..=1_000_000).contains(&self.daily_out)
            || !(0..=1_000_000).contains(&self.receipt)
            || (self.receipt == 0 && self.daily_out == 0)
            || self.donor_id == Some(self.warehouse_id)
        {
            return Err(ApiError::bad(
                "Chọn 1–90 ngày, ngày nhập trong kỳ, độ trễ 0–90 ngày, nhu cầu 0–500% và ít nhất một lượng nhập hoặc xuất (tối đa 1.000.000).",
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Serialize, sqlx::FromRow)]
struct Bin {
    code: String,
    zone: String,
    zone_name: String,
    aisle: i16,
    rack: i16,
    tier: i16,
    bin: i16,
    capacity: i64,
    used: i64,
    quantity: i64,
    priority: i32,
    active: bool,
    compatible: bool,
    others: Value,
}
#[derive(Serialize)]
struct Change {
    index: usize,
    delta: i64,
}
#[derive(Serialize)]
struct Day {
    day: i32,
    opening: i64,
    inbound: i64,
    rejected: i64,
    demand: i64,
    outbound: i64,
    shortage: i64,
    closing: i64,
    changes: Vec<Change>,
}
#[derive(Default, Serialize)]
struct Outcome {
    inbound: i64,
    outbound: i64,
    shortage: i64,
    rejected: i64,
    closing: i64,
    pending: i64,
    first_shortage: Option<i32>,
    timeline: Vec<Day>,
}

fn simulate(plan: &Plan, bins: &[Bin], unit: i64, preferred: &str, variant: bool) -> Outcome {
    let arrival = plan.receipt_day + if variant { plan.delay } else { 0 };
    let percent = if variant { plan.demand_pct } else { 100 };
    let mut stock: Vec<i64> = bins.iter().map(|b| b.quantity).collect();
    let mut result = Outcome {
        closing: stock.iter().sum(),
        pending: if arrival > plan.days { plan.receipt } else { 0 },
        ..Default::default()
    };
    let mut order: Vec<usize> = (0..bins.len()).filter(|&i| bins[i].active).collect();
    order.sort_by_key(|&i| (bins[i].priority, i));
    // Cumulative rounding avoids losing fractional demand on each day independently.
    let cumulative = |day: i32| (i64::from(day) * plan.daily_out * percent + 50) / 100;
    for day in 1..=plan.days {
        let mut changes = Vec::new();
        let opening = result.closing;
        let requested = if day == arrival { plan.receipt } else { 0 };
        let mut rejected = requested;
        if requested > 0 {
            let mut putaway: Vec<_> = order
                .iter()
                .copied()
                .filter(|&i| bins[i].compatible)
                .collect();
            putaway.sort_by_key(|&i| {
                (
                    bins[i].zone != preferred,
                    stock[i] == 0,
                    bins[i].priority,
                    i,
                )
            });
            for i in putaway {
                if rejected == 0 {
                    break;
                }
                let b = &bins[i];
                let free = b.capacity - b.used + (b.quantity - stock[i]) * unit;
                let received = (free / unit).min(rejected);
                if received > 0 {
                    stock[i] += received;
                    rejected -= received;
                    changes.push(Change {
                        index: i,
                        delta: received,
                    });
                }
            }
        }
        let inbound = requested - rejected;
        let demand = cumulative(day) - cumulative(day - 1);
        let mut shortage = demand;
        for &i in &order {
            if shortage == 0 {
                break;
            }
            let picked = shortage.min(stock[i]);
            if picked > 0 {
                stock[i] -= picked;
                shortage -= picked;
                changes.push(Change {
                    index: i,
                    delta: -picked,
                });
            }
        }
        let outbound = demand - shortage;
        result.inbound += inbound;
        result.outbound += outbound;
        result.rejected += rejected;
        result.shortage += shortage;
        result.closing = opening + inbound - outbound;
        if shortage > 0 {
            result.first_shortage.get_or_insert(day);
        }
        result.timeline.push(Day {
            day,
            opening,
            inbound,
            rejected,
            demand,
            outbound,
            shortage,
            closing: result.closing,
            changes,
        });
    }
    result
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WarehouseQuery {
    warehouse_id: Uuid,
}

#[derive(Serialize, sqlx::FromRow)]
struct Outbound {
    warehouse_id: Uuid,
    product_id: Uuid,
    outbound: i64,
}

// Operations use all posted movements in one authorized warehouse, independent of the author.
// Keep the same 28 complete Vietnam business days for the queue and the selected SKU.
async fn outbound_28(
    db: &mut sqlx::PgConnection,
    warehouse: Uuid,
    product: Option<Uuid>,
) -> Result<Vec<Outbound>> {
    Ok(sqlx::query_as(
        "SELECT m.warehouse_id, m.product_id, (-sum(m.quantity_delta))::bigint AS outbound
         FROM stock_movements m JOIN products p ON p.id=m.product_id AND p.active
         JOIN warehouses w ON w.id=m.warehouse_id AND w.active
         WHERE m.warehouse_id=$1 AND ($2::uuid IS NULL OR m.product_id=$2) AND m.quantity_delta<0
           AND m.occurred_at>=((now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date-28)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh'
           AND m.occurred_at<((now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh'
         GROUP BY m.warehouse_id, m.product_id ORDER BY m.product_id",
    )
    .bind(warehouse)
    .bind(product)
    .fetch_all(db)
    .await?)
}

pub async fn priorities(
    State(state): State<AppState>,
    actor: Actor,
    Query(query): Query<WarehouseQuery>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Operations)?;
    let mut tx = state
        .pool
        .begin_with("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .await?;
    actor.scope(&mut *tx, query.warehouse_id).await?;
    let inventory: Vec<Value> = sqlx::query_scalar(
        "SELECT jsonb_build_object('warehouse_id',i.warehouse_id,'product_id',i.product_id,
            'sku',p.sku,'name',p.name,'active',p.active,'purchase_price',p.purchase_price::text,
            'quantity',i.quantity,'minimum_stock',i.minimum_stock,'target_stock',i.target_stock,
            'maximum_stock',i.maximum_stock)
         FROM inventory i JOIN products p ON p.id=i.product_id AND p.active
         JOIN warehouses w ON w.id=i.warehouse_id AND w.active
         WHERE i.warehouse_id=$1 ORDER BY p.sku",
    )
    .bind(query.warehouse_id)
    .fetch_all(&mut *tx)
    .await?;
    let totals = outbound_28(&mut tx, query.warehouse_id, None).await?;
    tx.commit().await?;
    Ok(Json(json!({"inventory":inventory,"product_report":totals})))
}

pub async fn run(
    State(state): State<AppState>,
    actor: Actor,
    Json(plan): Json<Plan>,
) -> Result<Json<Value>> {
    actor.web_duty(&state, crate::auth::WebDuty::Operations)?;
    plan.validate()?;
    // Establish the snapshot before any statement preparation on a pooled connection.
    let mut tx = state
        .pool
        .begin_with("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .await?;
    actor.scope(&mut *tx, plan.warehouse_id).await?;
    let donor = if let Some(id) = plan.donor_id {
        actor.scope(&mut *tx, id).await?;
        Some(
            sqlx::query_scalar::<_, Value>(
                "SELECT jsonb_build_object('name',w.name,'quantity',coalesce(i.quantity,0),
               'minimum',coalesce(i.minimum_stock,0),'id',w.id)
             FROM warehouses w JOIN location_setup ls ON ls.warehouse_id=w.id AND ls.ready
             LEFT JOIN inventory i ON i.warehouse_id=w.id AND i.product_id=$2
             WHERE w.id=$1 AND w.active",
            )
            .bind(id)
            .bind(plan.product_id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or_else(ApiError::missing)?,
        )
    } else {
        None
    };
    let history = outbound_28(&mut tx, plan.warehouse_id, Some(plan.product_id))
        .await?
        .first()
        .map_or(0, |row| row.outbound);
    let (sku,name,unit,preferred,quantity,minimum,threshold,as_of):(String,String,i64,String,i64,i64,i32,chrono::DateTime<chrono::Utc>)=
        sqlx::query_as("SELECT p.sku,p.name,s.capacity_units_per_item,s.preferred_zone,coalesce(i.quantity,0),coalesce(i.minimum_stock,0),ls.near_full_percent,now()
          FROM products p JOIN product_storage_profiles s ON s.product_id=p.id
          JOIN warehouses w ON w.id=$1 AND w.active JOIN location_setup ls ON ls.warehouse_id=w.id AND ls.ready
          LEFT JOIN inventory i ON i.warehouse_id=w.id AND i.product_id=p.id WHERE p.active AND p.id=$2")
        .bind(plan.warehouse_id).bind(plan.product_id).fetch_optional(&mut *tx).await?
        .ok_or_else(|| ApiError::bad("Kho hoặc sản phẩm chưa sẵn sàng. Kiểm tra trạng thái, bố trí kho và hồ sơ lưu trữ."))?;
    let bins:Vec<Bin>=sqlx::query_as(
        "SELECT l.code,z.code AS zone,z.name AS zone_name,a.number AS aisle,r.number AS rack,l.tier,l.bin,
         l.maximum_capacity AS capacity,l.used_capacity::bigint AS used,coalesce(i.quantity,0) AS quantity,
         l.access_priority AS priority,l.effective_active AS active,
         (sp.storage_class=ANY(l.allowed_storage_classes) AND (NOT sp.fragile OR l.allows_fragile)) AS compatible,
         coalesce((SELECT jsonb_agg(jsonb_build_object('sku',p.sku,'name',p.name,'quantity',v.quantity) ORDER BY p.sku)
           FROM inventory_locations v JOIN products p ON p.id=v.product_id
           WHERE v.location_id=l.id AND v.product_id<>$2 AND v.quantity>0),'[]'::jsonb) AS others
         FROM location_capacity l JOIN warehouse_racks r ON r.id=l.rack_id
         JOIN warehouse_aisles a ON a.id=r.aisle_id JOIN warehouse_zones z ON z.id=a.zone_id
         JOIN product_storage_profiles sp ON sp.product_id=$2
         LEFT JOIN inventory_locations i ON i.location_id=l.id AND i.product_id=$2
         WHERE l.warehouse_id=$1 ORDER BY l.code LIMIT 4097")
         .bind(plan.warehouse_id).bind(plan.product_id).fetch_all(&mut *tx).await?;
    let pending_inbound: Value = sqlx::query_scalar(
        "SELECT jsonb_build_object('documents', count(DISTINCT t.id), 'quantity', coalesce(sum(i.quantity),0),
            'first_code', (array_agg(t.code ORDER BY t.occurred_at,t.id))[1])
         FROM stock_transactions t JOIN stock_transaction_items i ON i.transaction_id=t.id
         WHERE t.warehouse_id=$1 AND i.product_id=$2 AND t.kind='IN' AND t.status='PENDING'",
    )
    .bind(plan.warehouse_id)
    .bind(plan.product_id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    if bins.is_empty() || bins.len() > 4096 {
        return Err(ApiError::bad("Mô phỏng hỗ trợ kho có từ 1 đến 4.096 ô."));
    }
    if bins.iter().map(|b| b.quantity).sum::<i64>() != quantity
        || bins
            .iter()
            .any(|b| b.used > b.capacity || b.used < b.quantity * unit)
    {
        return Err(ApiError::conflict(
            "Tồn trong ô và sổ kho chưa khớp. Cần đối soát trước khi mô phỏng.",
        ));
    }
    let baseline = simulate(&plan, &bins, unit, &preferred, false);
    let scenario = simulate(&plan, &bins, unit, &preferred, true);
    Ok(Json(
        json!({"warehouse_id":plan.warehouse_id,"as_of":as_of,"sku":sku,"name":name,"unit":unit,"opening":quantity,
        "minimum":minimum,"threshold":threshold,"bins":bins,"baseline":baseline,"scenario":scenario,"donor":donor,"out_28":history,"pending_inbound":pending_inbound}),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn plan() -> Plan {
        Plan {
            warehouse_id: Uuid::nil(),
            product_id: Uuid::nil(),
            days: 3,
            daily_out: 3,
            receipt: 6,
            receipt_day: 1,
            delay: 1,
            demand_pct: 150,
            donor_id: None,
        }
    }
    fn bin() -> Bin {
        Bin {
            code: "slot".into(),
            zone: "A".into(),
            zone_name: "A".into(),
            aisle: 1,
            rack: 1,
            tier: 1,
            bin: 1,
            capacity: 20,
            used: 12,
            quantity: 4,
            priority: 1,
            active: true,
            compatible: true,
            others: json!([]),
        }
    }
    #[test]
    fn receipt_precedes_picking_and_shared_capacity_is_respected() {
        let result = simulate(&plan(), &[bin()], 2, "A", false);
        assert_eq!(
            (
                result.inbound,
                result.rejected,
                result.outbound,
                result.shortage,
                result.closing
            ),
            (4, 2, 8, 1, 0)
        );
        assert_eq!(result.first_shortage, Some(3));
        let day = &result.timeline[0];
        assert_eq!((day.changes[0].delta, day.changes[1].delta), (4, -3));
    }
    #[test]
    fn delayed_receipt_uses_freed_space_and_rounds_cumulative_demand() {
        let result = simulate(&plan(), &[bin()], 2, "A", true);
        assert_eq!(
            (
                result.inbound,
                result.rejected,
                result.outbound,
                result.shortage,
                result.closing
            ),
            (6, 0, 10, 4, 0)
        );
        assert_eq!(result.first_shortage, Some(1));
        let result = simulate(&Plan { delay: 3, ..plan() }, &[bin()], 2, "A", true);
        assert_eq!((result.pending, result.rejected, result.inbound), (6, 0, 0));
    }
    #[test]
    fn respects_permissions_of_bins_and_replays_every_change() {
        let mut bins = vec![bin(), bin(), bin()];
        bins[0].active = false;
        bins[1].compatible = false;
        let run = simulate(&plan(), &bins, 2, "A", false);
        assert_eq!(run.inbound, 4);
        let mut stock = [4, 4, 4];
        for day in run.timeline {
            for change in day.changes {
                assert_ne!(change.index, 0);
                if change.delta > 0 {
                    assert_eq!(change.index, 2);
                }
                stock[change.index] += change.delta;
                assert!((0..=8).contains(&stock[change.index]));
            }
            assert_eq!(day.closing, stock.iter().sum::<i64>());
        }
    }
    #[test]
    fn rejects_invalid_ranges_and_noop() {
        for invalid in [
            Plan { days: 0, ..plan() },
            Plan {
                receipt_day: 4,
                ..plan()
            },
            Plan {
                demand_pct: 501,
                ..plan()
            },
            Plan {
                delay: -1,
                ..plan()
            },
            Plan {
                receipt: 0,
                daily_out: 0,
                ..plan()
            },
        ] {
            assert!(invalid.validate().is_err());
        }
        assert!(
            Plan {
                days: 90,
                receipt_day: 90,
                demand_pct: 0,
                delay: 90,
                ..plan()
            }
            .validate()
            .is_ok()
        );
    }
}
