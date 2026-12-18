use crate::{
    auth::{hash_password, validate_password},
    error::{ApiError, Result},
};
use chrono::{NaiveDate, TimeZone, Utc};
use rust_decimal::Decimal;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

mod historical;
mod consumer;

fn id(key: &str) -> Uuid {
    Uuid::new_v5(&Uuid::NAMESPACE_OID, key.as_bytes())
}
fn demo_category(index: usize) -> usize {
    match index {
        0 | 1 => 0,
        2 | 3 => 1,
        4 => 5,
        _ => index % 8,
    }
}
fn demo_cost(index: usize) -> i64 {
    if index < 5 {
        return [250000, 450000, 150000, 1200000, 300000][index];
    }
    let base = [
        185000, 890000, 2150000, 3250000, 670000, 495000, 1750000, 845000,
    ][demo_category(index)];
    base + ((index * 37) % 19) as i64 * 25000
}
fn demo_name(index: usize) -> String {
    let names = [
        [
            "Chuột không dây",
            "Bàn phím văn phòng",
            "Hub USB-C",
            "Bộ bàn phím chuột",
        ],
        [
            "SSD NVMe 1TB",
            "USB 128GB",
            "Ổ cứng HDD 2TB",
            "Thẻ nhớ 256GB",
        ],
        [
            "RAM DDR5 16GB",
            "Bo mạch chủ B760",
            "CPU Core i5",
            "Tản nhiệt CPU",
        ],
        [
            "Màn hình IPS 24 inch",
            "Màn hình QHD 27 inch",
            "Màn hình văn phòng 22 inch",
            "Màn hình gaming 165Hz",
        ],
        [
            "Router Wi-Fi 6",
            "Switch Gigabit 8 cổng",
            "Bộ phát Wi-Fi Mesh",
            "Card mạng PCIe",
        ],
        [
            "Tai nghe có dây",
            "Loa vi tính 2.0",
            "Micro USB",
            "Tai nghe Bluetooth",
        ],
        [
            "Webcam Full HD",
            "Máy quét mã vạch",
            "Đế laptop",
            "Bộ chia HDMI",
        ],
        [
            "Nguồn máy tính 650W",
            "Bộ lưu điện UPS",
            "Sạc laptop USB-C",
            "Ổ cắm chống sét",
        ],
    ];
    format!(
        "{} TS-{:03}",
        names[demo_category(index)][(index / 8) % 4],
        index + 1
    )
}
struct DemoDocument {
    warehouse: usize,
    kind: &'static str,
    date: chrono::DateTime<Utc>,
    lines: Vec<(usize, i64)>,
}
struct DemoRandom(u64);
impl DemoRandom {
    fn next(&mut self, upper: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % upper as u64) as usize
    }
}
fn demo_documents() -> Vec<DemoDocument> {
    let mut random = DemoRandom(78_2026_1204);
    let mut balances = vec![vec![0_i64; 500]; 2];
    let mut result = Vec::with_capacity(5000);
    let opening = NaiveDate::from_ymd_opt(2025, 11, 1).expect("fixture date");
    for n in 0..5000 {
        let warehouse = if n < 200 {
            n % 2
        } else {
            random.next(100).div_euclid(58).min(1)
        };
        let indices = if n < 200 {
            let base = ((n / 2) % 100) * 5;
            (base..base + 5).collect::<Vec<_>>()
        } else {
            let mut indices = Vec::with_capacity(5);
            while indices.len() < 5 {
                let band = random.next(100);
                let index = if band < 45 {
                    random.next(40)
                } else if band < 75 {
                    40 + random.next(120)
                } else {
                    160 + random.next(340)
                };
                if !indices.contains(&index) {
                    indices.push(index);
                }
            }
            indices
        };
        let mut inbound = n < 200 || random.next(100) < 23;
        let mut lines = indices
            .into_iter()
            .map(|index| {
                let demand = if index < 40 {
                    3
                } else if index < 160 {
                    2
                } else {
                    1
                };
                let quantity = if n < 200 {
                    80 + random.next(241) as i64
                } else if inbound {
                    25 + random.next(71) as i64
                } else {
                    (1 + random.next(12) as i64) * demand
                };
                (index, quantity)
            })
            .collect::<Vec<_>>();
        if !inbound
            && lines
                .iter()
                .any(|(index, quantity)| balances[warehouse][*index] < *quantity)
        {
            inbound = true;
            for (_, quantity) in &mut lines {
                *quantity = 35 + random.next(86) as i64;
            }
        }
        for (index, quantity) in &lines {
            balances[warehouse][*index] += if inbound { *quantity } else { -*quantity };
        }
        let offset = if n < 200 {
            0
        } else {
            1 + (((n - 200) as i64).pow(2) * 393 / (4799_i64.pow(2)))
        };
        let day = opening + chrono::Duration::days(offset);
        let local_hour = 8 + random.next(10) as u32;
        let date = Utc.from_utc_datetime(
            &day.and_hms_opt(
                local_hour - 7,
                random.next(60) as u32,
                random.next(60) as u32,
            )
            .expect("fixture time"),
        );
        result.push(DemoDocument {
            warehouse,
            kind: if inbound { "IN" } else { "OUT" },
            date,
            lines,
        });
    }
    result
}
async fn document(
    tx: &mut Transaction<'_, Postgres>,
    key: &str,
    warehouse: Uuid,
    actor: Uuid,
    kind: &str,
    date: chrono::DateTime<Utc>,
    lines: &[(Uuid, i64, i64)],
) -> Result<()> {
    let document = id(key);
    sqlx::query("INSERT INTO stock_transactions(id,code,warehouse_id,kind,created_by,occurred_at,notes) VALUES($1,$2,$3,$4,$5,$6,'Dữ liệu doanh nghiệp giả lập')").bind(document).bind(key).bind(warehouse).bind(kind).bind(actor).bind(date).execute(&mut **tx).await?;
    for (product, quantity, cost) in lines {
        sqlx::query("INSERT INTO stock_transaction_items(transaction_id,product_id,quantity,unit_cost) VALUES($1,$2,$3,$4)").bind(document).bind(product).bind(quantity).bind(Decimal::from(*cost)).execute(&mut **tx).await?;
    }
    sqlx::query("UPDATE stock_transactions SET status='PENDING' WHERE id=$1")
        .bind(document)
        .execute(&mut **tx)
        .await?;
    sqlx::query("SELECT post_stock($1,$2)")
        .bind(document)
        .bind(actor)
        .execute(&mut **tx)
        .await?;
    Ok(())
}
pub async fn run(pool: &PgPool, mode: &str) -> Result<()> {
    if mode == "consumer" {
        return consumer::run(pool).await;
    }
    if mode == "historical" {
        return historical::run(pool).await;
    }
    if !["golden", "demo"].contains(&mode) {
        return Err(ApiError::bad("Seed mode must be golden, demo, consumer or historical"));
    }
    let password = std::env::var("SEED_PASSWORD")
        .map_err(|_| ApiError::bad("SEED_PASSWORD is required; no default credentials"))?;
    validate_password(&password)?;
    let hash = hash_password(&password)?;
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(784100)")
        .execute(&mut *tx)
        .await?;
    let completed: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM seed_history WHERE name=$1)")
            .bind(mode)
            .fetch_one(&mut *tx)
            .await?;
    if completed {
        tx.commit().await?;
        tracing::info!(mode, "seed already applied");
        return Ok(());
    }
    let occupied: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users)")
        .fetch_one(&mut *tx)
        .await?;
    if occupied {
        return Err(ApiError::conflict(
            "Seed requires an empty database; use an isolated test/demo project",
        ));
    }
    for i in 1..=2 {
        sqlx::query("INSERT INTO warehouses(id,code,name,address) VALUES($1,$2,$3,$4)")
            .bind(id(&format!("WH{i:03}")))
            .bind(format!("WH{i:03}"))
            .bind(if i == 1 {
                "Kho Hà Nội"
            } else {
                "Kho Hồ Chí Minh"
            })
            .bind("TechSupply Việt Nam — dữ liệu giả lập")
            .execute(&mut *tx)
            .await?;
    }
    for (i, username) in [
        "admin", "manager", "staff", "manager2", "staff2", "staff3", "staff4", "staff5",
    ]
    .iter()
    .enumerate()
    {
        let user = id(username);
        let role = if i == 0 {
            "ADMIN"
        } else if [1, 3].contains(&i) {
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
        let wh = if i == 3 || i >= 4 { "WH002" } else { "WH001" };
        sqlx::query("INSERT INTO user_warehouses(user_id,warehouse_id) VALUES($1,$2)")
            .bind(user)
            .bind(id(wh))
            .execute(&mut *tx)
            .await?;
    }
    for (i, name) in [
        "Phụ kiện",
        "Lưu trữ",
        "Linh kiện",
        "Màn hình",
        "Mạng",
        "Âm thanh",
        "Thiết bị văn phòng",
        "Nguồn điện",
    ]
    .iter()
    .enumerate()
    {
        sqlx::query("INSERT INTO categories(id,code,name) VALUES($1,$2,$3)")
            .bind(id(&format!("CAT{i}")))
            .bind(format!("CAT{:02}", i + 1))
            .bind(name)
            .execute(&mut *tx)
            .await?;
    }
    for i in 1..=20 {
        sqlx::query(
            "INSERT INTO suppliers(id,code,name,contact) VALUES($1,$2,$3,'Dữ liệu giả lập')",
        )
        .bind(id(&format!("SUP{i}")))
        .bind(format!("SUP{i:03}"))
        .bind(format!("Nhà cung cấp TechSupply {i:02}"))
        .execute(&mut *tx)
        .await?;
    }
    let golden_names = [
        "Chuột máy tính",
        "Bàn phím cơ",
        "USB 64GB",
        "SSD 1TB",
        "Tai nghe",
    ];
    let costs = [250000_i64, 450000, 150000, 1200000, 300000];
    let count = if mode == "golden" { 5 } else { 500 };
    for i in 0..count {
        let sku = format!("SP{:03}", i + 1);
        let name = if i < 5 {
            golden_names[i].to_string()
        } else {
            demo_name(i)
        };
        sqlx::query(
            "INSERT INTO products(id,sku,name,category_id,purchase_price) VALUES($1,$2,$3,$4,$5)",
        )
        .bind(id(&sku))
        .bind(&sku)
        .bind(name)
        .bind(id(&format!(
            "CAT{}",
            if mode == "golden" {
                i % 8
            } else {
                demo_category(i)
            }
        )))
        .bind(Decimal::from(if mode == "golden" {
            costs[i % 5]
        } else {
            demo_cost(i)
        }))
        .execute(&mut *tx)
        .await?;
    }
    if mode == "golden" {
        for (key, kind, day, quantities) in [
            ("GOLDEN-OPENING", "IN", 0, [100, 60, 150, 30, 80]),
            ("GOLDEN-IN", "IN", 10, [60, 40, 100, 20, 60]),
            ("GOLDEN-OUT", "OUT", 20, [120, 35, 180, 42, 20]),
        ] {
            let date = if day == 0 {
                Utc.with_ymd_and_hms(2026, 10, 31, 5, 0, 0).single()
            } else {
                Utc.with_ymd_and_hms(2026, 11, day, 5, 0, 0).single()
            }
            .ok_or_else(|| ApiError::bad("Invalid fixture date"))?;
            let lines = (0..5)
                .map(|i| (id(&format!("SP{:03}", i + 1)), quantities[i], costs[i]))
                .collect::<Vec<_>>();
            document(&mut tx, key, id("WH001"), id("admin"), kind, date, &lines).await?;
        }
        for (i, (min, target, max)) in [
            (50_i64, 120_i64, 200_i64),
            (20, 60, 100),
            (60, 150, 250),
            (10, 30, 60),
            (20, 60, 100),
        ]
        .iter()
        .enumerate()
        {
            sqlx::query("UPDATE inventory SET minimum_stock=$3,target_stock=$4,maximum_stock=$5 WHERE warehouse_id=$1 AND product_id=$2").bind(id("WH001")).bind(id(&format!("SP{:03}",i+1))).bind(min).bind(target).bind(max).execute(&mut *tx).await?;
        }
    } else {
        let mut balances = vec![vec![0_i64; 500]; 2];
        for (n, entry) in demo_documents().into_iter().enumerate() {
            let warehouse = entry.warehouse;
            let lines = entry
                .lines
                .iter()
                .map(|(index, quantity)| {
                    balances[warehouse][*index] += if entry.kind == "IN" {
                        *quantity
                    } else {
                        -*quantity
                    };
                    (
                        id(&format!("SP{:03}", index + 1)),
                        *quantity,
                        demo_cost(*index),
                    )
                })
                .collect::<Vec<_>>();
            document(
                &mut tx,
                &format!("DEMO-{n:05}"),
                id(&format!("WH{:03}", warehouse + 1)),
                id("admin"),
                entry.kind,
                entry.date,
                &lines,
            )
            .await?;
        }
        for (warehouse, rows) in balances.iter().enumerate() {
            for (i, _) in rows.iter().enumerate() {
                let demand = if i < 40 {
                    3_i64
                } else if i < 160 {
                    2
                } else {
                    1
                };
                let min = 10 * demand;
                let target = 40 * demand;
                let max = 100 * demand;
                sqlx::query("UPDATE inventory SET minimum_stock=$3,target_stock=$4,maximum_stock=$5 WHERE warehouse_id=$1 AND product_id=$2").bind(id(&format!("WH{:03}",warehouse+1))).bind(id(&format!("SP{:03}",i+1))).bind(min).bind(target).bind(max).execute(&mut *tx).await?;
            }
        }
    }
    sqlx::query("INSERT INTO seed_history(name) VALUES($1)")
        .bind(mode)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    tracing::info!(mode, "reproducible synthetic dataset seeded");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Datelike;
    #[test]
    fn demo_is_reproducible_varied_and_never_oversells() {
        let first = demo_documents();
        let second = demo_documents();
        let mut balances = vec![vec![0_i64; 500]; 2];
        let mut outbound = vec![0_i64; 500];
        let mut days = std::collections::HashMap::new();
        assert_eq!(first.len(), 5000);
        for (entry, repeated) in first.iter().zip(second.iter()) {
            assert_eq!(
                (entry.warehouse, entry.kind, entry.date, &entry.lines),
                (
                    repeated.warehouse,
                    repeated.kind,
                    repeated.date,
                    &repeated.lines
                )
            );
            assert_eq!(entry.lines.len(), 5);
            assert_eq!(
                entry
                    .lines
                    .iter()
                    .map(|(i, _)| *i)
                    .collect::<std::collections::HashSet<_>>()
                    .len(),
                5
            );
            for (index, quantity) in &entry.lines {
                assert!(*quantity > 0);
                balances[entry.warehouse][*index] += if entry.kind == "IN" {
                    *quantity
                } else {
                    -*quantity
                };
                assert!(balances[entry.warehouse][*index] >= 0);
                if entry.kind == "OUT" {
                    outbound[*index] += quantity;
                    *days.entry(entry.date.date_naive()).or_insert(0) += quantity;
                }
            }
        }
        outbound.sort_unstable_by(|a, b| b.cmp(a));
        assert!(
            outbound[..10]
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len()
                > 5
        );
        assert!(
            days.values()
                .collect::<std::collections::HashSet<_>>()
                .len()
                > 50
        );
        assert!(first.iter().any(|e| e.date.year() == 2025));
        assert!(first.iter().any(|e| e.date.year() == 2026));
    }
}
