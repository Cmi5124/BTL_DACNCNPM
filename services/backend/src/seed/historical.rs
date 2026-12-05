//! Fixed-seed business planning; every stock change still goes through post_stock.
use super::{DemoRandom, demo_category, demo_cost, demo_name, id};
use crate::{
    auth::{hash_password, validate_password},
    error::{ApiError, Result},
};
use chrono::{Datelike, Duration, NaiveDate, TimeZone, Utc};
use rust_decimal::{Decimal, RoundingStrategy};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use sqlx::PgPool;

const SCENARIO: &str = include_str!("../../../../datasets/historical-v3.json");
const PERIOD_START: &str = "2023-12-01";
const PERIOD_END: &str = "2026-11-30";
const OPENING_DATE: &str = "2023-11-30";

#[derive(Clone, Deserialize)]
struct Month {
    month: String,
    inbound: usize,
    outbound: usize,
}
#[derive(Clone, Deserialize)]
struct Window {
    start_hour: u32,
    end_hour: u32,
    weight: usize,
}
#[derive(Clone, Deserialize)]
struct Scenario {
    schema_version: u32,
    random_seed: u64,
    period_start: String,
    period_end: String,
    opening_date: String,
    timezone: String,
    monthly_targets: Vec<Month>,
    growth_percent: std::collections::HashMap<String, i64>,
    monthly_demand_percent: [i64; 12],
    inbound_weekday_weights: [u64; 7],
    outbound_weekday_weights: [u64; 7],
    daily_jitter_basis_points: usize,
    intraday_windows: Vec<Window>,
    warehouse_share_percent: [usize; 2],
    outbound_selection_group_weights: [u64; 3],
    group_sku_counts: [usize; 3],
    group_inbound_ranges: [[i64; 2]; 3],
    group_outbound_ranges: [[i64; 2]; 3],
    group_reservoirs: [i64; 3],
    category_names: [String; 8],
    category_peak_months: [Vec<u32>; 8],
    price_anchor_months: Vec<String>,
    price_anchors: Vec<Vec<Decimal>>,
}
impl Scenario {
    fn parse(raw: &str) -> Result<Self> {
        let config: Self = serde_json::from_str(raw)
            .map_err(|_| ApiError::bad("Invalid historical scenario schema"))?;
        if config.schema_version != 1
            || config.random_seed == 0
            || config.period_start != PERIOD_START
            || config.period_end != PERIOD_END
            || config.opening_date != OPENING_DATE
            || config.timezone != "Asia/Ho_Chi_Minh"
            || config.monthly_targets.len() != 36
            || config.group_sku_counts != [100, 150, 250]
            || config.warehouse_share_percent.iter().sum::<usize>() != 100
            || config.daily_jitter_basis_points > 1500
            || config.inbound_weekday_weights[6] != 0
            || config.outbound_weekday_weights[6] != 0
            || config.inbound_weekday_weights[..6].contains(&0)
            || config.outbound_weekday_weights[..6].contains(&0)
            || config
                .monthly_demand_percent
                .iter()
                .any(|n| !(1..=200).contains(n))
            || config.group_reservoirs.iter().any(|n| *n <= 0)
            || config
                .intraday_windows
                .iter()
                .map(|w| w.weight)
                .sum::<usize>()
                != 100
            || config
                .intraday_windows
                .iter()
                .any(|w| w.start_hour < 8 || w.end_hour > 18 || w.start_hour >= w.end_hour)
            || config.price_anchors.len() != 5
            || config.price_anchor_months.len() != 6
            || config
                .price_anchors
                .iter()
                .any(|r| r.len() != 6 || r.iter().any(|p| *p <= Decimal::ZERO))
        {
            return Err(ApiError::bad(
                "Historical scenario violates the versioned business contract",
            ));
        }
        for ranges in [&config.group_inbound_ranges, &config.group_outbound_ranges] {
            if ranges
                .iter()
                .any(|r| r[0] <= 0 || r[1] < r[0] || r[1] > 1_000_000)
            {
                return Err(ApiError::bad("Invalid historical quantity distribution"));
            }
        }
        let first = NaiveDate::parse_from_str(PERIOD_START, "%Y-%m-%d").expect("contract date");
        for (offset, month) in config.monthly_targets.iter().enumerate() {
            let serial = first.year() * 12 + first.month0() as i32 + offset as i32;
            let expected = format!("{:04}-{:02}", serial / 12, serial % 12 + 1);
            if month.month != expected || month.inbound == 0 || month.outbound == 0 {
                return Err(ApiError::bad(
                    "Historical months must be consecutive and complete",
                ));
            }
        }
        if config
            .monthly_targets
            .iter()
            .map(|m| m.inbound)
            .sum::<usize>()
            != 6697
            || config
                .monthly_targets
                .iter()
                .map(|m| m.outbound)
                .sum::<usize>()
                != 13390
            || ["2023", "2024", "2025", "2026"]
                .iter()
                .any(|y| !config.growth_percent.contains_key(*y))
        {
            return Err(ApiError::bad("Historical exact targets do not reconcile"));
        }
        Ok(config)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Line {
    product: usize,
    quantity: i64,
    cost: Decimal,
}
#[derive(Clone, Debug, PartialEq)]
struct Document {
    code: String,
    warehouse: usize,
    kind: &'static str,
    date: chrono::DateTime<Utc>,
    supplier: Option<usize>,
    lines: Vec<Line>,
}
fn group(index: usize) -> usize {
    if index < 100 {
        0
    } else if index < 250 {
        1
    } else {
        2
    }
}
fn date(text: &str) -> NaiveDate {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").expect("versioned contract date")
}
fn base_reservoir(config: &Scenario, warehouse: usize, index: usize) -> i64 {
    config.group_reservoirs[group(index)] * if warehouse == 0 { 110 } else { 90 } / 100
}
fn reservoir(config: &Scenario, warehouse: usize, index: usize, month: &str) -> i64 {
    let base = base_reservoir(config, warehouse, index);
    let profile = if index >= 485 {
        base
    } else if index >= 460 {
        base * 4 / 5
    } else if index >= 400 {
        base / 8
    } else if index >= 325 {
        base * 4
    } else {
        base
    };
    (profile * if month == "2025-08" { 125 } else { 100 } / 100).max(2)
}
fn allocation(total: usize, weighted: &[(NaiveDate, u64)]) -> Vec<(NaiveDate, usize)> {
    let denominator = weighted.iter().map(|(_, w)| *w).sum::<u64>();
    let mut allocated = weighted
        .iter()
        .map(|(d, w)| (*d, (total as u64 * w / denominator) as usize))
        .collect::<Vec<_>>();
    let mut ranks = weighted
        .iter()
        .enumerate()
        .map(|(n, (d, w))| (n, total as u64 * w % denominator, *d))
        .collect::<Vec<_>>();
    ranks.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));
    let remaining = total - allocated.iter().map(|(_, n)| *n).sum::<usize>();
    for (index, _, _) in ranks.into_iter().take(remaining) {
        allocated[index].1 += 1;
    }
    allocated
}
fn timestamp(config: &Scenario, rng: &mut DemoRandom, day: NaiveDate) -> chrono::DateTime<Utc> {
    let mut slot = rng.next(100);
    let mut window = &config.intraday_windows[0];
    for candidate in &config.intraday_windows {
        window = candidate;
        if slot < candidate.weight {
            break;
        }
        slot -= candidate.weight;
    }
    let seconds = window.start_hour * 3600
        + rng.next(((window.end_hour - window.start_hour) * 3600) as usize) as u32;
    Utc.from_utc_datetime(
        &day.and_hms_opt(seconds / 3600 - 7, seconds / 60 % 60, seconds % 60)
            .expect("local business timestamp"),
    )
}
fn pick(rng: &mut DemoRandom, weights: &[u64]) -> Result<usize> {
    let total = weights.iter().sum::<u64>();
    if total == 0 || total > usize::MAX as u64 {
        return Err(ApiError::bad(
            "Historical planner has no eligible product; nothing posted",
        ));
    }
    let mut selected = rng.next(total as usize) as u64;
    for (index, weight) in weights.iter().enumerate() {
        if selected < *weight {
            return Ok(index);
        }
        selected -= *weight;
    }
    Err(ApiError::bad("Invalid historical selection weights"))
}
fn category_weight(config: &Scenario, warehouse: usize, index: usize, day: NaiveDate) -> u64 {
    let category = demo_category(index);
    let month = day.format("%Y-%m").to_string();
    let seasonal = if config.category_peak_months[category].contains(&day.month()) {
        140
    } else {
        100
    };
    let market = if (month == "2024-09" && category == 3)
        || (month == "2025-03" && category == 4)
        || (month == "2026-09" && category == 6)
    {
        180
    } else {
        100
    };
    let warehouse_bias = if (category + warehouse).is_multiple_of(3) {
        120
    } else {
        95
    };
    seasonal * market * warehouse_bias / 10_000
}
fn supplier(rng: &mut DemoRandom, index: usize, day: NaiveDate) -> Result<usize> {
    let category = demo_category(index);
    let weights = (0..20)
        .map(|s| {
            let preference = if s % 8 == category {
                300
            } else if (s + 3) % 8 == category {
                160
            } else {
                40
            };
            let delivery = if (day.ordinal() as usize + s).is_multiple_of(7) {
                30
            } else {
                100
            };
            let supply = if day.year() == 2025 && day.month() == 6 && category == 1 && s % 8 == 1 {
                45
            } else {
                100
            };
            preference * delivery * supply / 1000
        })
        .collect::<Vec<_>>();
    pick(rng, &weights)
}
fn price(
    config: &Scenario,
    rng: &mut DemoRandom,
    index: usize,
    supplier: usize,
    day: NaiveDate,
    quantity: i64,
) -> Decimal {
    let month_serial = day.year() * 12 + day.month0() as i32;
    let base = if index < 5 {
        let anchors = config
            .price_anchor_months
            .iter()
            .map(|m| date(&format!("{m}-01")))
            .map(|d| d.year() * 12 + d.month0() as i32)
            .collect::<Vec<_>>();
        let left = anchors
            .iter()
            .rposition(|m| *m <= month_serial)
            .unwrap_or(0);
        if left == anchors.len() - 1 {
            config.price_anchors[index][left]
        } else {
            let elapsed = Decimal::from(month_serial - anchors[left]);
            let length = Decimal::from(anchors[left + 1] - anchors[left]);
            config.price_anchors[index][left]
                + (config.price_anchors[index][left + 1] - config.price_anchors[index][left])
                    * elapsed
                    / length
        }
    } else {
        Decimal::from(demo_cost(index))
    };
    let supplier_offset = ((supplier * 37) % 701) as i64 - 350;
    let month_offset =
        ((day.month0() as usize * 53 + demo_category(index) * 29) % 401) as i64 - 200;
    let jitter = rng.next(401) as i64 - 200;
    let event = if demo_category(index) == 2 && day.year() == 2024 && day.month() == 6 {
        112
    } else if demo_category(index) == 2 && day.year() == 2026 && day.month() == 5 {
        118
    } else {
        100
    };
    let discount = if quantity >= 80 { 98 } else { 100 };
    (base * Decimal::from(10_000 + supplier_offset + month_offset + jitter) / Decimal::from(10_000)
        * Decimal::from(event)
        / Decimal::from(100)
        * Decimal::from(discount)
        / Decimal::from(100))
    .round_dp_with_strategy(6, RoundingStrategy::MidpointAwayFromZero)
}
fn plan(config: &Scenario) -> Result<Vec<Document>> {
    let mut rng = DemoRandom(config.random_seed);
    let mut result = Vec::with_capacity(20287);
    let mut balances = vec![vec![0_i64; 500]; 2];
    let mut last_out = vec![vec![date(OPENING_DATE); 500]; 2];
    for (warehouse, balance_rows) in balances.iter_mut().enumerate() {
        for chunk in 0..100 {
            let day = date(OPENING_DATE);
            let sup = supplier(&mut rng, chunk * 5, day)?;
            let mut lines = Vec::with_capacity(5);
            for (index, balance) in balance_rows.iter_mut().enumerate().skip(chunk * 5).take(5) {
                let target = reservoir(config, warehouse, index, "2023-11");
                let quantity = (target * (85 + rng.next(31) as i64) / 100).max(1);
                *balance = quantity;
                lines.push(Line {
                    product: index,
                    quantity,
                    cost: price(config, &mut rng, index, sup, day, quantity),
                });
            }
            result.push(Document {
                code: format!("HIST-V3-OPEN-WH{:03}-{chunk:03}", warehouse + 1),
                warehouse,
                kind: "IN",
                date: timestamp(config, &mut rng, day),
                supplier: Some(sup),
                lines,
            });
        }
    }
    let mut schedule = Vec::with_capacity(20087);
    let mut serial = 0;
    for (month_index, month) in config.monthly_targets.iter().enumerate() {
        let first = date(&format!("{}-01", month.month));
        let mut days = Vec::new();
        let mut current = first;
        while current.month() == first.month() {
            if current.weekday().num_days_from_monday() != 6 {
                days.push(current);
            }
            current += Duration::days(1);
        }
        for (kind, count, weights) in [
            ("IN", month.inbound, &config.inbound_weekday_weights),
            ("OUT", month.outbound, &config.outbound_weekday_weights),
        ] {
            let weighted = days
                .iter()
                .map(|d| {
                    let jitter = 10_000 - config.daily_jitter_basis_points
                        + rng.next(2 * config.daily_jitter_basis_points + 1);
                    (
                        *d,
                        weights[d.weekday().num_days_from_monday() as usize] * jitter as u64,
                    )
                })
                .collect::<Vec<_>>();
            for (day, count) in allocation(count, &weighted) {
                let share = (config.warehouse_share_percent[0] as i64
                    + (month_index as i64 * 7 % 9)
                    - 4) as usize;
                let first_warehouse = (count * share + 50) / 100;
                for n in 0..count {
                    // Rotate a fixed quota rather than make all daily warehouse counts random.
                    let warehouse = if (n + month_index) % count.max(1) < first_warehouse {
                        0
                    } else {
                        1
                    };
                    schedule.push(Document {
                        code: format!("HIST-V3-{kind}-{:08}-{serial:05}", day.format("%Y%m%d")),
                        warehouse,
                        kind,
                        date: timestamp(config, &mut rng, day),
                        supplier: None,
                        lines: Vec::new(),
                    });
                    serial += 1;
                }
            }
        }
    }
    schedule.sort_by(|a, b| a.date.cmp(&b.date).then(a.code.cmp(&b.code)));
    for mut doc in schedule {
        let day = (doc.date + Duration::hours(7)).date_naive();
        let month = day.format("%Y-%m").to_string();
        let mut indices = Vec::with_capacity(5);
        for _ in 0..5 {
            let due_drain = (460..485)
                .filter(|i| {
                    let due_day = 25 + (*i - 460) % 6;
                    day.year() == 2026
                        && day.month() == 11
                        && day.day() >= due_day as u32
                        && balances[doc.warehouse][*i] > 0
                        && !indices.contains(i)
                })
                .collect::<Vec<_>>();
            let due_slow = (300..315)
                .filter(|i| {
                    day >= date("2026-11-02")
                        && last_out[doc.warehouse][*i] < date("2026-09-01")
                        && balances[doc.warehouse][*i] > 1
                        && !indices.contains(i)
                })
                .collect::<Vec<_>>();
            let weights = (0..500)
                .map(|index| {
                    if indices.contains(&index) || index >= 485 {
                        return 0;
                    }
                    let available = balances[doc.warehouse][index];
                    if doc.kind == "IN" {
                        if (460..485).contains(&index) && day >= date("2026-11-25") {
                            return 0;
                        }
                        let target = reservoir(config, doc.warehouse, index, &month);
                        let deficit = (target - available).max(0) as u64;
                        let supply = if month == "2025-06" && demo_category(index) == 1 {
                            50
                        } else {
                            100
                        };
                        return (1 + deficit * 100 / target as u64)
                            * category_weight(config, doc.warehouse, index, day)
                            * supply
                            / 100;
                    }
                    if available
                        <= if (400..460).contains(&index) || (300..315).contains(&index) {
                            1
                        } else {
                            0
                        }
                    {
                        return 0;
                    }
                    if !due_drain.is_empty() {
                        return if due_drain.contains(&index) { 1 } else { 0 };
                    }
                    if !due_slow.is_empty() {
                        return if due_slow.contains(&index) { 1 } else { 0 };
                    }
                    if (300..315).contains(&index) && day >= date("2026-09-01") {
                        return 0;
                    }
                    let g = group(index);
                    let profile = 70 + (index * 13 % 61) as u64;
                    let age = (day - last_out[doc.warehouse][index]).num_days();
                    let freshness = if age > 65 { 180 } else { 100 };
                    let event = if month == "2025-11" && g == 0 {
                        150
                    } else {
                        100
                    };
                    config.outbound_selection_group_weights[g] * 10_000
                        / config.group_sku_counts[g] as u64
                        * profile
                        * category_weight(config, doc.warehouse, index, day)
                        * freshness
                        * event
                        / 1_000_000
                })
                .collect::<Vec<_>>();
            indices.push(pick(&mut rng, &weights)?);
        }
        let sup = if doc.kind == "IN" {
            Some(supplier(&mut rng, indices[0], day)?)
        } else {
            None
        };
        doc.supplier = sup;
        for index in indices {
            let g = group(index);
            let available = balances[doc.warehouse][index];
            let quantity = if doc.kind == "IN" {
                let [minimum, maximum] = config.group_inbound_ranges[g];
                let deficit = (reservoir(config, doc.warehouse, index, &month) - available).max(1);
                let nominal = minimum + rng.next((maximum - minimum + 1) as usize) as i64;
                nominal.min(deficit.max(1)).max(1)
            } else if (460..485).contains(&index)
                && day.year() == 2026
                && day.month() == 11
                && day.day() >= 25 + (index as u32 - 460) % 6
            {
                available
            } else if (300..315).contains(&index) && day >= date("2026-11-02") {
                1 + (index + doc.warehouse) as i64 % 4
            } else {
                let [minimum, maximum] = config.group_outbound_ranges[g];
                let nominal = minimum + rng.next((maximum - minimum + 1) as usize) as i64;
                let growth = config.growth_percent[&day.year().to_string()];
                let seasonal = config.monthly_demand_percent[day.month0() as usize];
                let event = match month.as_str() {
                    "2024-02" => 72,
                    "2024-11" => 120,
                    "2026-02" => 65,
                    "2026-11" => 125,
                    _ => 100,
                };
                (nominal * growth * seasonal * event / 1_000_000).max(1)
            };
            let quantity = if doc.kind == "OUT" {
                quantity.min(
                    (available
                        - if (400..460).contains(&index) || (300..315).contains(&index) {
                            1
                        } else {
                            0
                        })
                    .max(1),
                )
            } else {
                quantity
            };
            let cost = sup
                .map(|s| price(config, &mut rng, index, s, day, quantity))
                .unwrap_or(Decimal::ZERO);
            balances[doc.warehouse][index] += if doc.kind == "IN" {
                quantity
            } else {
                -quantity
            };
            if balances[doc.warehouse][index] < 0 {
                return Err(ApiError::bad(
                    "Historical plan oversells; database unchanged",
                ));
            }
            if doc.kind == "OUT" {
                last_out[doc.warehouse][index] = day;
            }
            doc.lines.push(Line {
                product: index,
                quantity,
                cost,
            });
        }
        result.push(doc);
    }
    result.sort_by(|a, b| a.date.cmp(&b.date).then(a.code.cmp(&b.code)));
    if result.len() != 20287
        || result.iter().any(|d| d.lines.len() != 5)
        || balances
            .iter()
            .any(|rows| rows[460..485].iter().any(|n| *n != 0))
    {
        return Err(ApiError::bad(
            "Historical planner did not meet count/stockout contract",
        ));
    }
    Ok(result)
}

pub(super) async fn run(pool: &PgPool) -> Result<()> {
    let config = Scenario::parse(SCENARIO)?;
    let database: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(pool)
        .await?;
    if !["ai_ims_demo_v3", "ai_ims_v020_historical_repro"].contains(&database.as_str()) {
        return Err(ApiError::bad(
            "Historical seed only permits the isolated v3 or v020 reproduction database",
        ));
    }
    let password =
        std::env::var("SEED_PASSWORD").map_err(|_| ApiError::bad("SEED_PASSWORD required"))?;
    validate_password(&password)?;
    let hash = hash_password(&password)?;
    let marker = format!("historical_v3:{:x}", Sha256::digest(SCENARIO.as_bytes()));
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(784103)")
        .execute(&mut *tx)
        .await?;
    let done: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM seed_history WHERE name=$1)")
        .bind(&marker)
        .fetch_one(&mut *tx)
        .await?;
    if done {
        tx.commit().await?;
        tracing::info!("historical seed already applied");
        return Ok(());
    }
    let occupied: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM users) OR EXISTS(SELECT 1 FROM stock_transactions)",
    )
    .fetch_one(&mut *tx)
    .await?;
    if occupied {
        return Err(ApiError::conflict(
            "Historical seed requires an empty isolated database; existing records retained",
        ));
    }
    let documents = plan(&config)?;
    for warehouse in 0..2 {
        sqlx::query("INSERT INTO warehouses(id,code,name,address) VALUES($1,$2,$3,'TechSupply synthetic historical scenario')").bind(id(&format!("WH{:03}",warehouse+1))).bind(format!("WH{:03}",warehouse+1)).bind(if warehouse==0 {"Kho Hà Nội"} else {"Kho Hồ Chí Minh"}).execute(&mut *tx).await?;
    }
    for (index, username) in [
        "admin", "manager", "staff", "manager2", "staff2", "staff3", "staff4", "staff5",
    ]
    .iter()
    .enumerate()
    {
        let user = id(username);
        let role = if index == 0 {
            "ADMIN"
        } else if [1, 3].contains(&index) {
            "MANAGER"
        } else {
            "STAFF"
        };
        sqlx::query(
            "INSERT INTO users(id,username,display_name,password_hash) VALUES($1,$2,$3,$4)",
        )
        .bind(user)
        .bind(username)
        .bind(format!("TechSupply {username}"))
        .bind(&hash)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "INSERT INTO user_roles(user_id,role_id) SELECT $1,id FROM roles WHERE name=$2",
        )
        .bind(user)
        .bind(role)
        .execute(&mut *tx)
        .await?;
        sqlx::query("INSERT INTO user_warehouses(user_id,warehouse_id) VALUES($1,$2)")
            .bind(user)
            .bind(id(if index == 3 || index >= 4 {
                "WH002"
            } else {
                "WH001"
            }))
            .execute(&mut *tx)
            .await?;
    }
    for (index, name) in config.category_names.iter().enumerate() {
        sqlx::query("INSERT INTO categories(id,code,name) VALUES($1,$2,$3)")
            .bind(id(&format!("CAT{index}")))
            .bind(format!("CAT{:02}", index + 1))
            .bind(name)
            .execute(&mut *tx)
            .await?;
    }
    for index in 1..=20 {
        sqlx::query("INSERT INTO suppliers(id,code,name,contact) VALUES($1,$2,$3,'Synthetic supplier profile; lead time not an operational fact')").bind(id(&format!("SUP{index}"))).bind(format!("SUP{index:03}")).bind(format!("Nhà cung cấp TechSupply {index:02}")).execute(&mut *tx).await?;
    }
    for index in 0..500 {
        let sku = format!("SP{:03}", index + 1);
        let name = if index < 5 {
            [
                "Chuột máy tính",
                "Bàn phím cơ",
                "USB 64GB",
                "SSD 1TB",
                "Tai nghe",
            ][index]
                .to_owned()
        } else {
            demo_name(index)
        };
        sqlx::query(
            "INSERT INTO products(id,sku,name,category_id,purchase_price) VALUES($1,$2,$3,$4,$5)",
        )
        .bind(id(&sku))
        .bind(sku)
        .bind(name)
        .bind(id(&format!("CAT{}", demo_category(index))))
        .bind(Decimal::from(demo_cost(index)))
        .execute(&mut *tx)
        .await?;
    }
    for doc in &documents {
        let document = id(&doc.code);
        sqlx::query("INSERT INTO stock_transactions(id,code,warehouse_id,supplier_id,kind,created_by,occurred_at,notes) VALUES($1,$2,$3,$4,$5,$6,$7,'Synthetic historical v3; business date is simulated, creation/posting time is actual')").bind(document).bind(&doc.code).bind(id(&format!("WH{:03}",doc.warehouse+1))).bind(doc.supplier.map(|s|id(&format!("SUP{}",s+1)))).bind(doc.kind).bind(id("admin")).bind(doc.date).execute(&mut *tx).await?;
        for line in &doc.lines {
            sqlx::query("INSERT INTO stock_transaction_items(transaction_id,product_id,quantity,unit_cost) VALUES($1,$2,$3,$4)").bind(document).bind(id(&format!("SP{:03}",line.product+1))).bind(line.quantity).bind(line.cost).execute(&mut *tx).await?;
        }
        sqlx::query("UPDATE stock_transactions SET status='PENDING' WHERE id=$1")
            .bind(document)
            .execute(&mut *tx)
            .await?;
        sqlx::query("SELECT post_stock($1,$2)")
            .bind(document)
            .bind(id("admin"))
            .execute(&mut *tx)
            .await?;
    }
    for warehouse in 0..2 {
        for index in 0..500 {
            let base = base_reservoir(&config, warehouse, index);
            sqlx::query("UPDATE inventory SET minimum_stock=$3,target_stock=$4,maximum_stock=$5 WHERE warehouse_id=$1 AND product_id=$2").bind(id(&format!("WH{:03}",warehouse+1))).bind(id(&format!("SP{:03}",index+1))).bind(base/4).bind(base).bind(base*2).execute(&mut *tx).await?;
        }
    }
    let (documents_count,items_count,movements_count,mismatches):(i64,i64,i64,i64)=sqlx::query_as("SELECT (SELECT count(*) FROM stock_transactions),(SELECT count(*) FROM stock_transaction_items),(SELECT count(*) FROM stock_movements),(SELECT count(*) FROM inventory i WHERE i.quantity<>(SELECT coalesce(sum(m.quantity_delta),0) FROM stock_movements m WHERE m.warehouse_id=i.warehouse_id AND m.product_id=i.product_id))").fetch_one(&mut *tx).await?;
    if (documents_count, items_count, movements_count, mismatches) != (20287, 101435, 101435, 0) {
        return Err(ApiError::bad(
            "Historical posting reconciliation failed; transaction rolled back",
        ));
    }
    sqlx::query("INSERT INTO seed_history(name) VALUES($1)")
        .bind(marker)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    tracing::info!(
        documents = documents_count,
        items = items_count,
        movements = movements_count,
        "historical dataset committed atomically"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scenario_rejects_invalid_seed_dates_and_targets() {
        for (field, value) in [
            ("random_seed", serde_json::json!(0)),
            ("period_end", serde_json::json!("2026-12-01")),
            ("group_sku_counts", serde_json::json!([100, 100, 300])),
        ] {
            let mut changed: serde_json::Value = serde_json::from_str(SCENARIO).unwrap();
            changed[field] = value;
            assert!(Scenario::parse(&changed.to_string()).is_err());
        }
        let mut changed: serde_json::Value = serde_json::from_str(SCENARIO).unwrap();
        changed["monthly_targets"][0]["outbound"] = serde_json::json!(366);
        assert!(Scenario::parse(&changed.to_string()).is_err());
    }
    #[test]
    fn historical_plan_is_reproducible_exact_chronological_and_never_oversells() {
        let config = Scenario::parse(SCENARIO).unwrap();
        let first = plan(&config).unwrap();
        assert_eq!(first, plan(&config).unwrap());
        let mut balances = vec![vec![0_i64; 500]; 2];
        let mut counts = std::collections::BTreeMap::<(String, &str), usize>::new();
        let mut previous = first[0].date;
        for document in &first {
            assert!(document.date >= previous);
            previous = document.date;
            assert_eq!(
                document
                    .lines
                    .iter()
                    .map(|l| l.product)
                    .collect::<std::collections::HashSet<_>>()
                    .len(),
                5
            );
            let local = (document.date + Duration::hours(7)).date_naive();
            if !document.code.contains("OPEN") {
                assert_ne!(local.weekday().num_days_from_monday(), 6);
                assert!((date(PERIOD_START)..=date(PERIOD_END)).contains(&local));
                *counts
                    .entry((local.format("%Y-%m").to_string(), document.kind))
                    .or_default() += 1;
            }
            for line in &document.lines {
                assert!(line.quantity > 0 && line.cost >= Decimal::ZERO && line.cost.scale() <= 6);
                balances[document.warehouse][line.product] += if document.kind == "IN" {
                    line.quantity
                } else {
                    -line.quantity
                };
                assert!(balances[document.warehouse][line.product] >= 0);
            }
        }
        for month in &config.monthly_targets {
            assert_eq!(counts[&(month.month.clone(), "IN")], month.inbound);
            assert_eq!(counts[&(month.month.clone(), "OUT")], month.outbound);
        }
        assert_eq!(
            first.iter().filter(|d| d.code.contains("OPEN")).count(),
            200
        );
        assert!(
            first
                .iter()
                .any(|d| (d.date + Duration::hours(7)).date_naive() == date("2024-02-29"))
        );
        assert!(balances.iter().all(|b| b[460..485].iter().all(|n| *n == 0)));
    }
}
