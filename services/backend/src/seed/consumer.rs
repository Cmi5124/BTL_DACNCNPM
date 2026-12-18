//! Seed only the disposable consumer-goods demonstration database.
use crate::{
    auth::hash_password,
    error::{ApiError, Result},
};
use sqlx::PgPool;
use std::io::Read;

pub(super) async fn run(pool: &PgPool) -> Result<()> {
    let mut tx = pool.begin().await?;
    let database: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&mut *tx)
        .await?;
    if database != "ai_ims_test_consumer_47" || std::env::var("APP_ENV").as_deref() != Ok("test") {
        return Err(ApiError::bad(
            "Consumer demo requires ai_ims_test_consumer_47 in test mode",
        ));
    }
    sqlx::query("SELECT pg_advisory_xact_lock(470030)")
        .execute(&mut *tx)
        .await?;
    let ready: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT FROM seed_history WHERE name='consumer-47-v1')")
            .fetch_one(&mut *tx)
            .await?;
    if ready {
        return Ok(());
    }
    let occupied: bool = sqlx::query_scalar("SELECT EXISTS(SELECT FROM users UNION ALL SELECT FROM warehouses UNION ALL SELECT FROM products UNION ALL SELECT FROM categories UNION ALL SELECT FROM suppliers UNION ALL SELECT FROM seed_history)").fetch_one(&mut *tx).await?;
    if occupied {
        return Err(ApiError::conflict("Consumer demo needs an empty database"));
    }
    // The existing local demo password is supplied by the operator via stdin only.
    let mut input = String::new();
    std::io::stdin()
        .take(132)
        .read_to_string(&mut input)
        .map_err(|_| ApiError::bad("Missing demo login secret"))?;
    let password = input.trim_end_matches(['\r', '\n']);
    if !(9..=128).contains(&password.len()) || password.contains(['\r', '\n']) {
        return Err(ApiError::bad("Invalid local demo secret"));
    }
    for (username, name, role) in [
        ("admin", "Quản trị kho", "ADMIN"),
        ("manager", "Quản lý Hà Nội", "MANAGER"),
        ("staff", "Nhân viên Hà Nội", "STAFF"),
        ("manager2", "Quản lý TP.HCM", "MANAGER"),
        ("staff2", "Nhân viên TP.HCM", "STAFF"),
    ] {
        sqlx::query("WITH u AS (INSERT INTO users(username,display_name,password_hash) VALUES($1,$2,$3) RETURNING id) INSERT INTO user_roles SELECT u.id, r.id FROM u CROSS JOIN roles r WHERE r.name=$4")
            .bind(username).bind(name).bind(hash_password(password)?).bind(role).execute(&mut *tx).await?;
    }
    sqlx::query("SET LOCAL statement_timeout='60s'")
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(include_str!("consumer.sql"))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
