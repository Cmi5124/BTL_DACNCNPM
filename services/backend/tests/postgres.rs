use ai_ims_backend::{AppState, router, seed};
use reqwest::{Client, StatusCode};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

#[path = "support/agent.rs"]
mod agent_tests;
#[path = "support/llm.rs"]
mod llm_tests;
#[path = "support/internal_ai.rs"]
mod internal_ai_tests;
#[path = "support/locations.rs"]
mod location_tests;

fn id(key: &str) -> Uuid {
    Uuid::new_v5(&Uuid::NAMESPACE_OID, key.as_bytes())
}
async fn setup(pool: &PgPool) -> (String, Client) {
    seed::run(pool, "golden").await.expect("golden seed");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let mut state = AppState::new(pool.clone());
    state.ai_url = "http://127.0.0.1:1".into();
    tokio::spawn(async move {
        axum::serve(
            listener,
            router(state).into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .await
        .unwrap()
    });
    (format!("http://{address}/api/v1"), Client::new())
}
async fn token(client: &Client, url: &str, username: &str) -> String {
    let value:Value=client.post(format!("{url}/auth/login")).json(&json!({"username":username,"password":std::env::var("SEED_PASSWORD").expect("test seed password")})).send().await.unwrap().error_for_status().unwrap().json().await.unwrap();
    value["token"].as_str().unwrap().to_string()
}
async fn request(
    client: &Client,
    url: &str,
    session: &str,
    method: reqwest::Method,
    path: &str,
    body: Value,
) -> (StatusCode, Value) {
    let response = client
        .request(method, format!("{url}{path}"))
        .bearer_auth(session)
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = response.status();
    (status, response.json().await.unwrap())
}
async fn document(pool: &PgPool, warehouse: Uuid, kind: &str, lines: &[(Uuid, i64, i64)]) -> Uuid {
    let id = Uuid::new_v4();
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("INSERT INTO stock_transactions(id,code,warehouse_id,kind,created_by) VALUES($1,$2,$3,$4,$5)").bind(id).bind(id.to_string()).bind(warehouse).bind(kind).bind(crate::id("admin")).execute(&mut *tx).await.unwrap();
    for (product, quantity, cost) in lines {
        sqlx::query("INSERT INTO stock_transaction_items(transaction_id,product_id,quantity,unit_cost) VALUES($1,$2,$3,$4)").bind(id).bind(product).bind(quantity).bind(Decimal::from(*cost)).execute(&mut *tx).await.unwrap();
    }
    tx.commit().await.unwrap();
    id
}
async fn submit(pool: &PgPool, id: Uuid) {
    sqlx::query("UPDATE stock_transactions SET status='PENDING' WHERE id=$1")
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
}
async fn post(pool: &PgPool, doc: Uuid) -> std::result::Result<(), sqlx::Error> {
    sqlx::query("SELECT post_stock($1,$2)")
        .bind(doc)
        .bind(id("admin"))
        .execute(pool)
        .await
        .map(|_| ())
}
async fn quantity(pool: &PgPool, warehouse: Uuid, product: Uuid) -> i64 {
    sqlx::query_scalar("SELECT coalesce((SELECT quantity FROM inventory WHERE warehouse_id=$1 AND product_id=$2),0)").bind(warehouse).bind(product).fetch_one(pool).await.unwrap()
}
async fn product(pool: &PgPool) -> Uuid {
    let p = Uuid::new_v4();
    sqlx::query("INSERT INTO products(id,sku,name,category_id,purchase_price) VALUES($1,$2,'Test product',$3,100000)").bind(p).bind(p.to_string()).bind(id("CAT0")).execute(pool).await.unwrap();
    p
}

// HA19/HA20: dates/quantities below are independent boundary fixtures, not
// records or constants from the historical generator.
#[sqlx::test(migrations = "./migrations")]
async fn historical_activity_exact_90_day_and_new_product(pool: PgPool) {
    let (url, client) = setup(&pool).await;
    let session = token(&client, &url, "admin").await;
    let warehouse = id("WH001");
    async fn dated(pool: &PgPool, warehouse: Uuid, product: Uuid, kind: &str, qty: i64, date: &str) {
        let doc = document(pool, warehouse, kind, &[(product, qty, 100)]).await;
        sqlx::query("UPDATE stock_transactions SET occurred_at=$2::text::timestamptz WHERE id=$1")
            .bind(doc).bind(format!("{date}T09:00:00+07:00"))
            .execute(pool).await.unwrap();
        submit(pool, doc).await;
        post(pool, doc).await.unwrap();
    }
    let anchor = product(&pool).await;
    dated(&pool, warehouse, anchor, "IN", 1, "2026-11-30").await;
    for (first, last_out, out_qty, expected_dead, expected_slow) in [
        ("2026-09-02", None, 0, 0, 0), // observation age 89 days
        ("2026-09-01", None, 0, 1, 0), // observation age exactly 90 days
        ("2026-08-01", Some("2026-09-01"), 1, 1, 0), // last OUT exactly 90 days ago
        ("2026-08-01", Some("2026-09-02"), 6, 0, 0), // OUT 89 days ago, outside slow range
        ("2026-08-01", Some("2026-09-02"), 1, 0, 1), // first day of inclusive 90-day window
        ("2026-08-01", Some("2026-09-01"), 100, 0, 0), // zero balance is never dead stock
    ] {
        let p = product(&pool).await;
        dated(&pool, warehouse, p, "IN", 100, first).await;
        if let Some(last) = last_out {
            dated(&pool, warehouse, p, "OUT", out_qty, last).await;
        }
        let response: Value = client.get(format!("{url}/reports"))
            .bearer_auth(&session)
            .query(&[("start", "2026-11-01"), ("end", "2026-11-30"), ("sku", &p.to_string())])
            .send().await.unwrap().error_for_status().unwrap().json().await.unwrap();
        assert_eq!(response["historical"]["dead_stock"].as_array().unwrap().len(), expected_dead, "first={first} last={last_out:?}");
        assert_eq!(response["historical"]["slow_moving"].as_array().unwrap().len(), expected_slow, "first={first} last={last_out:?}");
        assert!(response["historical"]["dead_stock"].as_array().unwrap().iter().all(|r| r["sku"]==p.to_string()));
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn auth01_to_auth10_security_authorization(pool: PgPool) {
    let (url, c) = setup(&pool).await;
    let admin = token(&c, &url, "admin").await;
    let staff = token(&c, &url, "staff").await;
    let manager = token(&c, &url, "manager").await;
    assert_eq!(
        request(
            &c,
            &url,
            &admin,
            reqwest::Method::GET,
            "/auth/me",
            Value::Null
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        c.post(format!("{url}/auth/login"))
            .json(&json!({"username":"admin","password":"wrong"}))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        c.get(format!("{url}/inventory"))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        request(
            &c,
            &url,
            &staff,
            reqwest::Method::GET,
            "/users",
            Value::Null
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(request(&c,&url,&manager,reqwest::Method::PUT,&format!("/users/{}",id("manager")),json!({"username":"manager","display_name":"Manager","role":"ADMIN","active":true,"warehouse_ids":[]})).await.0,StatusCode::FORBIDDEN);
    assert_eq!(
        request(
            &c,
            &url,
            &staff,
            reqwest::Method::GET,
            &format!("/inventory?warehouse_id={}", id("WH002")),
            Value::Null
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(c.post(format!("{url}/auth/login")).json(&json!({"username":"staff","password":std::env::var("SEED_PASSWORD").unwrap(),"role":"ADMIN"})).send().await.unwrap().status(),StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        request(
            &c,
            &url,
            &staff,
            reqwest::Method::POST,
            "/ai/query",
            json!({"query":"Tồn kho?"})
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    sqlx::query("UPDATE sessions SET expires_at=now()-interval '1 second' WHERE token_hash=$1")
        .bind(ai_ims_backend::auth::hash_token(&manager))
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        request(
            &c,
            &url,
            &manager,
            reqwest::Method::GET,
            "/auth/me",
            Value::Null
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        request(
            &c,
            &url,
            &admin,
            reqwest::Method::POST,
            "/auth/logout",
            Value::Null
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        request(
            &c,
            &url,
            &admin,
            reqwest::Method::GET,
            "/auth/me",
            Value::Null
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );
    let hashes: Vec<String> = sqlx::query_scalar("SELECT password_hash FROM users")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert!(
        hashes.iter().all(|h| h.starts_with("$argon2id$")
            && !h.contains(&std::env::var("SEED_PASSWORD").unwrap()))
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn data01_to_data08_validation_and_security(pool: PgPool) {
    let (url, c) = setup(&pool).await;
    let admin = token(&c, &url, "admin").await;
    let body = json!({"sku":"TEST-SKU","name":"<script>alert(1)</script>","category_id":id("CAT0"),"purchase_price":"123.123456"});
    let (status, value) = request(
        &c,
        &url,
        &admin,
        reqwest::Method::POST,
        "/products",
        body.clone(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let created = value["id"].as_str().unwrap();
    assert_eq!(
        request(
            &c,
            &url,
            &admin,
            reqwest::Method::POST,
            "/products",
            body.clone()
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    let mut invalid = body.clone();
    invalid["sku"] = json!("INVALID-CATEGORY");
    invalid["category_id"] = json!(Uuid::new_v4());
    assert_eq!(
        request(
            &c,
            &url,
            &admin,
            reqwest::Method::POST,
            "/products",
            invalid
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    let mut negative = body;
    negative["sku"] = json!("NEGATIVE");
    negative["purchase_price"] = json!("-1");
    assert_eq!(
        request(
            &c,
            &url,
            &admin,
            reqwest::Method::POST,
            "/products",
            negative
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        request(
            &c,
            &url,
            &admin,
            reqwest::Method::PUT,
            &format!("/inventory/{}/{}/thresholds", id("WH001"), id("SP001")),
            json!({"minimum_stock":100,"target_stock":50,"maximum_stock":200})
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        request(
            &c,
            &url,
            &admin,
            reqwest::Method::DELETE,
            &format!("/products/{}", id("SP001")),
            Value::Null
        )
        .await
        .0,
        StatusCode::OK
    );
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM stock_transaction_items WHERE product_id=$1")
            .bind(id("SP001"))
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(count, 3);
    let (_, found) = request(
        &c,
        &url,
        &admin,
        reqwest::Method::GET,
        "/products?search=TEST-SKU",
        Value::Null,
    )
    .await;
    assert_eq!(found["items"][0]["id"], created);
    assert_eq!(found["items"][0]["name"], "<script>alert(1)</script>");
    assert_eq!(
        request(
            &c,
            &url,
            &admin,
            reqwest::Method::GET,
            "/products?page_size=101",
            Value::Null
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        request(
            &c,
            &url,
            &admin,
            reqwest::Method::GET,
            "/products?search=%27%3B%20DROP%20TABLE%20products%3B--",
            Value::Null
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(request(&c,&url,&admin,reqwest::Method::POST,"/products",json!({"sku":"A","name":"A","category_id":id("CAT0"),"purchase_price":"1","role":"ADMIN"})).await.0,StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        c.post(format!("{url}/products"))
            .bearer_auth(&admin)
            .header("Content-Type", "application/json")
            .body("a".repeat(70000))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::PAYLOAD_TOO_LARGE
    );
    assert_eq!(
        request(
            &c,
            &url,
            &admin,
            reqwest::Method::GET,
            "/products?page=0",
            Value::Null
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn inv01_to_inv16_atomicity_concurrency_cost(pool: PgPool) {
    seed::run(&pool, "golden").await.unwrap();
    let wh = id("WH001");
    for (out, expected) in [(30, 70), (100, 0), (101, 100)] {
        let p = product(&pool).await;
        let opening = document(&pool, wh, "IN", &[(p, 100, 100000)]).await;
        submit(&pool, opening).await;
        post(&pool, opening).await.unwrap();
        let doc = document(&pool, wh, "OUT", &[(p, out, 0)]).await;
        assert_eq!(quantity(&pool, wh, p).await, 100);
        submit(&pool, doc).await;
        assert_eq!(quantity(&pool, wh, p).await, 100);
        assert_eq!(post(&pool, doc).await.is_ok(), out <= 100);
        assert_eq!(quantity(&pool, wh, p).await, expected);
        if out <= 100 {
            post(&pool, doc).await.unwrap();
            assert_eq!(quantity(&pool, wh, p).await, expected);
            assert!(
                sqlx::query("UPDATE stock_transactions SET notes='edit' WHERE id=$1")
                    .bind(doc)
                    .execute(&pool)
                    .await
                    .is_err()
            );
        }
    }
    let p = product(&pool).await;
    let first = document(&pool, wh, "IN", &[(p, 100, 100000)]).await;
    submit(&pool, first).await;
    post(&pool, first).await.unwrap();
    let receipt = document(&pool, wh, "IN", &[(p, 50, 100000)]).await;
    submit(&pool, receipt).await;
    post(&pool, receipt).await.unwrap();
    assert_eq!(quantity(&pool, wh, p).await, 150);
    let cancel = document(&pool, wh, "OUT", &[(p, 1, 0)]).await;
    submit(&pool, cancel).await;
    sqlx::query("UPDATE stock_transactions SET status='CANCELLED' WHERE id=$1")
        .bind(cancel)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(quantity(&pool, wh, p).await, 150);
    let absent = Uuid::max();
    sqlx::query("INSERT INTO products(id,sku,name,category_id,purchase_price) VALUES($1,'ROLLBACK-LAST','Rollback last item',$2,0)").bind(absent).bind(id("CAT0")).execute(&pool).await.unwrap();
    let failed = document(&pool, wh, "OUT", &[(p, 20, 0), (absent, 1, 0)]).await;
    submit(&pool, failed).await;
    assert!(post(&pool, failed).await.is_err());
    assert_eq!(quantity(&pool, wh, p).await, 150);
    assert_eq!(quantity(&pool, wh, absent).await, 0);
    let race = product(&pool).await;
    let opening = document(&pool, wh, "IN", &[(race, 100, 1)]).await;
    submit(&pool, opening).await;
    post(&pool, opening).await.unwrap();
    let a = document(&pool, wh, "OUT", &[(race, 70, 0)]).await;
    let b = document(&pool, wh, "OUT", &[(race, 70, 0)]).await;
    submit(&pool, a).await;
    submit(&pool, b).await;
    let (x, y) = tokio::join!(post(&pool, a), post(&pool, b));
    assert_eq!(usize::from(x.is_ok()) + usize::from(y.is_ok()), 1);
    assert_eq!(quantity(&pool, wh, race).await, 30);
    let p2 = product(&pool).await;
    let cost = document(&pool, wh, "IN", &[(p2, 10, 100000)]).await;
    submit(&pool, cost).await;
    post(&pool, cost).await.unwrap();
    let cost2 = document(&pool, wh, "IN", &[(p2, 10, 200000)]).await;
    submit(&pool, cost2).await;
    let (x, y) = tokio::join!(post(&pool, cost2), post(&pool, cost2));
    x.unwrap();
    y.unwrap();
    assert_eq!(quantity(&pool, wh, p2).await, 20);
    let avg: Decimal = sqlx::query_scalar(
        "SELECT average_cost FROM inventory WHERE warehouse_id=$1 AND product_id=$2",
    )
    .bind(wh)
    .bind(p2)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(avg, Decimal::from(150000));
    let p3 = product(&pool).await;
    let a = document(&pool, wh, "IN", &[(p3, 10, 100)]).await;
    let b = document(&pool, wh, "IN", &[(p3, 20, 100)]).await;
    submit(&pool, a).await;
    submit(&pool, b).await;
    let (x, y) = tokio::join!(post(&pool, a), post(&pool, b));
    x.unwrap();
    y.unwrap();
    assert_eq!(quantity(&pool, wh, p3).await, 30);
    let mismatches:i64=sqlx::query_scalar("SELECT count(*) FROM inventory i WHERE i.quantity<>(SELECT coalesce(sum(m.quantity_delta),0) FROM stock_movements m WHERE m.warehouse_id=i.warehouse_id AND m.product_id=i.product_id)").fetch_one(&pool).await.unwrap();
    assert_eq!(mismatches, 0);
    let audit: i64 =
        sqlx::query_scalar("SELECT count(*) FROM audit_logs WHERE entity_id=$1 AND action='POST'")
            .bind(cost2)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(audit, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn inv05_to_inv07_invalid_quantities_and_state(pool: PgPool) {
    let (url, c) = setup(&pool).await;
    let admin = token(&c, &url, "admin").await;
    for quantity in [json!(0), json!(-1), json!(1.5)] {
        let(status,_)=request(&c,&url,&admin,reqwest::Method::POST,"/transactions",json!({"warehouse_id":id("WH001"),"kind":"IN","notes":"","items":[{"product_id":id("SP001"),"quantity":quantity,"unit_cost":"1"}]})).await;
        assert!(status == StatusCode::BAD_REQUEST || status == StatusCode::UNPROCESSABLE_ENTITY);
    }
    let doc = document(&pool, id("WH001"), "IN", &[(id("SP001"), 1, 1)]).await;
    assert!(post(&pool, doc).await.is_err());
    let (status,_)=request(&c,&url,&admin,reqwest::Method::PUT,&format!("/transactions/{}",id("GOLDEN-IN")),json!({"warehouse_id":id("WH001"),"kind":"IN","notes":"","items":[{"product_id":id("SP001"),"quantity":1,"unit_cost":"1"}]})).await;
    assert_eq!(status, StatusCode::CONFLICT);
}

#[sqlx::test(migrations = "./migrations")]
async fn dash01_to_dash15_golden_and_inv17_to_inv22(pool: PgPool) {
    let (url, c) = setup(&pool).await;
    let admin = token(&c, &url, "admin").await;
    let manager = token(&c, &url, "manager").await;
    let (status, d) = request(
        &c,
        &url,
        &admin,
        reqwest::Method::GET,
        &format!("/analytics?warehouse_id={}", id("WH001")),
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let m = &d["metrics"];
    for (key, expected) in [
        ("opening_stock", 420),
        ("inbound", 280),
        ("outbound", 397),
        ("closing_stock", 303),
        ("current_quantity", 303),
        ("low_stock_rate", 40),
        ("overstock_rate", 20),
    ] {
        assert_eq!(m[key].as_f64().unwrap(), expected as f64, "{key}");
    }
    assert_eq!(
        m["inventory_value"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::from(95350000)
    );
    assert_eq!(
        m["estimated_restock_cost"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::from(46400000)
    );
    let rows = d["inventory"].as_array().unwrap();
    assert_eq!(
        rows.iter()
            .filter(|r| r["stock_status"] == "LOW_STOCK")
            .map(|r| r["sku"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["SP001", "SP004"]
    );
    assert_eq!(
        rows.iter()
            .find(|r| r["stock_status"] == "OVERSTOCK")
            .unwrap()["sku"],
        "SP005"
    );
    assert_eq!(rows[0]["recommended_quantity"], 80);
    assert_eq!(rows[3]["recommended_quantity"], 22);
    assert_eq!(rows[1]["recommended_quantity"], 0);
    assert_eq!(d["top_outbound"][0]["sku"], "SP003");
    let (_, empty) = request(
        &c,
        &url,
        &admin,
        reqwest::Method::GET,
        "/analytics?start=2026-01-01&end=2026-01-31",
        Value::Null,
    )
    .await;
    assert_eq!(empty["metrics"]["inbound"], 0);
    assert_eq!(empty["metrics"]["outbound"], 0);
    assert_eq!(empty["daily"], json!([]));
    assert_eq!(empty["metrics"]["current_quantity"], 303);
    assert_eq!(
        request(
            &c,
            &url,
            &manager,
            reqwest::Method::GET,
            &format!("/analytics?warehouse_id={}", id("WH002")),
            Value::Null
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    for (min, max, expected) in [
        (40, 200, "NORMAL"),
        (41, 200, "LOW_STOCK"),
        (0, 40, "NORMAL"),
        (0, 39, "OVERSTOCK"),
    ] {
        sqlx::query("UPDATE inventory SET minimum_stock=$1,target_stock=$1,maximum_stock=$2 WHERE warehouse_id=$3 AND product_id=$4").bind(min as i64).bind(max as i64).bind(id("WH001")).bind(id("SP001")).execute(&pool).await.unwrap();
        let (_, v) = request(
            &c,
            &url,
            &admin,
            reqwest::Method::GET,
            "/analytics",
            Value::Null,
        )
        .await;
        assert_eq!(v["inventory"][0]["stock_status"], expected);
    }
    let doc = document(&pool, id("WH001"), "IN", &[(id("SP001"), 1, 250000)]).await;
    submit(&pool, doc).await;
    post(&pool, doc).await.unwrap();
    let (_, v) = request(
        &c,
        &url,
        &admin,
        reqwest::Method::GET,
        "/analytics",
        Value::Null,
    )
    .await;
    assert_eq!(v["metrics"]["current_quantity"], 304);
    seed::run(&pool, "golden").await.unwrap();
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM products")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(total, 5);
    let normal = product(&pool).await;
    let opening = document(&pool, id("WH001"), "IN", &[(normal, 60, 1)]).await;
    submit(&pool, opening).await;
    post(&pool, opening).await.unwrap();
    assert_eq!(
        request(
            &c,
            &url,
            &admin,
            reqwest::Method::PUT,
            &format!("/inventory/{}/{normal}/thresholds", id("WH001")),
            json!({"minimum_stock":50,"target_stock":120,"maximum_stock":200})
        )
        .await
        .0,
        StatusCode::OK
    );
    let (_, v) = request(
        &c,
        &url,
        &admin,
        reqwest::Method::GET,
        "/analytics",
        Value::Null,
    )
    .await;
    let row = v["inventory"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["product_id"] == normal.to_string())
        .unwrap();
    assert_eq!(row["recommended_quantity"], 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn sec_t03_sec_t10_master_updates_and_user_scope(pool: PgPool) {
    let (url, c) = setup(&pool).await;
    let admin = token(&c, &url, "admin").await;
    let staff = token(&c, &url, "staff").await;
    let manager = token(&c, &url, "manager").await;
    let foreign = document(&pool, id("WH002"), "IN", &[(id("SP001"), 1, 1)]).await;
    submit(&pool, foreign).await;
    assert_eq!(
        request(
            &c,
            &url,
            &staff,
            reqwest::Method::GET,
            &format!("/transactions/{foreign}"),
            Value::Null
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        request(
            &c,
            &url,
            &manager,
            reqwest::Method::POST,
            &format!("/transactions/{foreign}/post"),
            json!({})
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    let false_success: i64 =
        sqlx::query_scalar("SELECT count(*) FROM audit_logs WHERE entity_id=$1 AND action='POST'")
            .bind(foreign)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(false_success, 0);
    for (resource, key, body) in [
        ("categories", "CAT0", json!({"name":"Updated category"})),
        (
            "suppliers",
            "SUP1",
            json!({"name":"Updated supplier","contact":"Test contact"}),
        ),
        (
            "warehouses",
            "WH001",
            json!({"name":"Updated warehouse","address":"Test address"}),
        ),
    ] {
        assert_eq!(
            request(
                &c,
                &url,
                &admin,
                reqwest::Method::PUT,
                &format!("/{resource}/{}", id(key)),
                body
            )
            .await
            .0,
            StatusCode::OK
        );
    }
    assert_eq!(
        request(
            &c,
            &url,
            &admin,
            reqwest::Method::PUT,
            &format!("/products/{}", id("SP001")),
            json!({"purchase_price":"123.456789"})
        )
        .await
        .0,
        StatusCode::OK
    );
    let exact: Decimal = sqlx::query_scalar("SELECT purchase_price FROM products WHERE id=$1")
        .bind(id("SP001"))
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(exact.to_string(), "123.456789");
    let mut user = json!({"username":"integration-user","display_name":"Integration User","password":std::env::var("SEED_PASSWORD").unwrap(),"role":"MANAGER","warehouse_ids":[id("WH001")],"active":true});
    let (status, result) = request(
        &c,
        &url,
        &admin,
        reqwest::Method::POST,
        "/users",
        user.clone(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let user_id = result["id"].as_str().unwrap();
    let session = token(&c, &url, "integration-user").await;
    assert_eq!(
        request(
            &c,
            &url,
            &session,
            reqwest::Method::GET,
            &format!("/inventory?warehouse_id={}", id("WH002")),
            Value::Null
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    user["role"] = json!("STAFF");
    user["warehouse_ids"] = json!([id("WH002")]);
    user.as_object_mut().unwrap().remove("password");
    assert_eq!(
        request(
            &c,
            &url,
            &admin,
            reqwest::Method::PUT,
            &format!("/users/{user_id}"),
            user
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        request(
            &c,
            &url,
            &session,
            reqwest::Method::GET,
            "/auth/me",
            Value::Null
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );
    let new_session = token(&c, &url, "integration-user").await;
    let (_, me) = request(
        &c,
        &url,
        &new_session,
        reqwest::Method::GET,
        "/auth/me",
        Value::Null,
    )
    .await;
    assert_eq!(me["role"], "STAFF");
    assert_eq!(me["warehouse_ids"], json!([id("WH002")]));
}

#[sqlx::test(migrations = "./migrations")]
async fn report_date_granularity_and_live_posting_proof(pool: PgPool) {
    let (url, c) = setup(&pool).await;
    let admin = token(&c, &url, "admin").await;
    for (group, length) in [("day", 61), ("week", 10), ("month", 2), ("quarter", 1), ("year", 1)] {
        let (status, data) = request(
            &c,
            &url,
            &admin,
            reqwest::Method::GET,
            &format!("/reports?start=2026-10-01&end=2026-11-30&granularity={group}"),
            Value::Null,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let series = data["timeline"].as_array().unwrap();
        assert_eq!(series.len(), length);
        assert_eq!(
            series
                .iter()
                .map(|r| r["inbound"].as_i64().unwrap())
                .sum::<i64>(),
            700
        );
        assert_eq!(
            series
                .iter()
                .map(|r| r["outbound"].as_i64().unwrap())
                .sum::<i64>(),
            397
        );
    }
    for path in [
        "/reports?granularity=fortnight",
        "/reports?start=2026-12-02&end=2026-11-01",
        "/reports?start=invalid",
    ] {
        let status = request(&c, &url, &admin, reqwest::Method::GET, path, Value::Null)
            .await
            .0;
        assert!(status == StatusCode::BAD_REQUEST || status == StatusCode::UNPROCESSABLE_ENTITY);
    }
    let path = "/reports?start=2026-11-01&end=2026-11-01&granularity=day";
    let (_, before) = request(&c, &url, &admin, reqwest::Method::GET, path, Value::Null).await;
    assert_eq!(before["metrics"]["inbound"], 0);
    for (kind, quantity) in [("IN", 37), ("OUT", 11)] {
        let input = json!({"warehouse_id":id("WH001"),"kind":kind,"notes":"Live report proof, not fixture KPI","occurred_at":"2026-11-01T00:05:00+07:00","items":[{"product_id":id("SP001"),"quantity":quantity,"unit_cost":"250000"}]});
        let (status, doc) = request(
            &c,
            &url,
            &admin,
            reqwest::Method::POST,
            "/transactions",
            input.clone(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let doc_id = doc["id"].as_str().unwrap();
        assert_eq!(
            request(
                &c,
                &url,
                &admin,
                reqwest::Method::POST,
                &format!("/transactions/{doc_id}/submit"),
                json!({})
            )
            .await
            .0,
            StatusCode::OK
        );
        assert_eq!(
            request(
                &c,
                &url,
                &admin,
                reqwest::Method::POST,
                &format!("/transactions/{doc_id}/post"),
                json!({})
            )
            .await
            .0,
            StatusCode::OK
        );
        assert_eq!(
            request(
                &c,
                &url,
                &admin,
                reqwest::Method::PUT,
                &format!("/transactions/{doc_id}"),
                input
            )
            .await
            .0,
            StatusCode::CONFLICT
        );
        let timestamp: chrono::DateTime<chrono::Utc> =
            sqlx::query_scalar("SELECT occurred_at FROM stock_movements WHERE transaction_id=$1")
                .bind(Uuid::parse_str(doc_id).unwrap())
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(timestamp.to_rfc3339(), "2026-10-31T17:05:00+00:00");
    }
    let (_, after) = request(&c, &url, &admin, reqwest::Method::GET, path, Value::Null).await;
    assert_eq!(after["metrics"]["inbound"], 37);
    assert_eq!(after["metrics"]["outbound"], 11);
    assert_eq!(after["metrics"]["closing_stock"], 446);
    assert_eq!(after["metrics"]["current_quantity"], 329);
    let independently_queried:(i64,i64)=sqlx::query_as("SELECT coalesce(sum(quantity_delta) FILTER(WHERE quantity_delta>0),0)::bigint,coalesce(sum(-quantity_delta) FILTER(WHERE quantity_delta<0),0)::bigint FROM stock_movements WHERE occurred_at >= '2026-10-31T17:00:00Z' AND occurred_at < '2026-11-01T17:00:00Z'").fetch_one(&pool).await.unwrap();
    assert_eq!(independently_queried, (37, 11));
    let rows = after["product_report"].as_array().unwrap();
    assert_eq!(
        rows.iter()
            .map(|r| r["opening_stock"].as_i64().unwrap())
            .sum::<i64>(),
        420
    );
    assert_eq!(
        rows.iter()
            .map(|r| r["closing_stock"].as_i64().unwrap())
            .sum::<i64>(),
        446
    );
    let (_, only_in) = request(
        &c,
        &url,
        &admin,
        reqwest::Method::GET,
        &format!("{path}&kind=IN"),
        Value::Null,
    )
    .await;
    assert_eq!(only_in["metrics"]["outbound"], 0);
    assert_eq!(only_in["metrics"]["closing_stock"], 446);
}

#[sqlx::test(migrations = "./migrations")]
async fn page_totals_dates_and_scope_boundaries(pool: PgPool) {
    let (url, c) = setup(&pool).await;
    let admin = token(&c, &url, "admin").await;
    let staff = token(&c, &url, "staff").await;
    for resource in [
        "products",
        "categories",
        "warehouses",
        "suppliers",
        "users",
        "transactions",
        "audit",
    ] {
        let (status, first) = request(
            &c,
            &url,
            &admin,
            reqwest::Method::GET,
            &format!("/{resource}?page_size=2"),
            Value::Null,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{resource}");
        assert!(first["total"].as_i64().unwrap() >= 2);
        let (status, last) = request(
            &c,
            &url,
            &admin,
            reqwest::Method::GET,
            &format!("/{resource}?page_size=2&page=999"),
            Value::Null,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(last["items"], json!([]));
        assert_eq!(last["total"], first["total"]);
    }
    let (_, filtered) = request(
        &c,
        &url,
        &admin,
        reqwest::Method::GET,
        "/products?search=SP001",
        Value::Null,
    )
    .await;
    assert_eq!(filtered["total"], 1);
    let (_, users) = request(
        &c,
        &url,
        &admin,
        reqwest::Method::GET,
        "/users?search=manager",
        Value::Null,
    )
    .await;
    assert_eq!(users["total"], 2);
    let (_, warehouses) = request(
        &c,
        &url,
        &staff,
        reqwest::Method::GET,
        "/warehouses?page_size=1",
        Value::Null,
    )
    .await;
    assert_eq!(warehouses["total"], 1);
    assert_eq!(warehouses["items"][0]["code"], "WH001");
    assert_eq!(
        request(
            &c,
            &url,
            &staff,
            reqwest::Method::GET,
            &format!("/reports?warehouse_id={}", id("WH002")),
            Value::Null
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    let base = json!({"warehouse_id":id("WH001"),"kind":"IN","notes":"date validation","items":[{"product_id":id("SP001"),"quantity":1,"unit_cost":"1"}]});
    for date in ["not-a-date", "1999-12-31T00:00:00Z", "2099-01-01T00:00:00Z"] {
        let mut input = base.clone();
        input["occurred_at"] = json!(date);
        let (status, _) = request(
            &c,
            &url,
            &admin,
            reqwest::Method::POST,
            "/transactions",
            input,
        )
        .await;
        assert!(status == StatusCode::BAD_REQUEST || status == StatusCode::UNPROCESSABLE_ENTITY);
    }
    let (status, doc) = request(
        &c,
        &url,
        &admin,
        reqwest::Method::POST,
        "/transactions",
        base.clone(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let mut update = base;
    update["occurred_at"] = json!("2026-11-02T09:30:00+07:00");
    assert_eq!(
        request(
            &c,
            &url,
            &admin,
            reqwest::Method::PUT,
            &format!("/transactions/{}", doc["id"].as_str().unwrap()),
            update
        )
        .await
        .0,
        StatusCode::OK
    );
    let (_, detail) = request(
        &c,
        &url,
        &admin,
        reqwest::Method::GET,
        &format!("/transactions/{}", doc["id"].as_str().unwrap()),
        Value::Null,
    )
    .await;
    assert_eq!(
        detail["occurred_at"]
            .as_str()
            .unwrap()
            .parse::<chrono::DateTime<chrono::Utc>>()
            .unwrap()
            .to_rfc3339(),
        "2026-11-02T02:30:00+00:00"
    );
}
