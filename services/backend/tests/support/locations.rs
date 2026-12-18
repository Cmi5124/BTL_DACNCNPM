use super::*;

async fn fixture(pool: &PgPool) -> (String, Client, Vec<Uuid>) {
    let (url, client) = setup(pool).await;
    let w = id("WH001");
    let z = Uuid::new_v4();
    let a = Uuid::new_v4();
    let r = Uuid::new_v4();
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("INSERT INTO location_setup(warehouse_id,scenario_version,scenario_hash,cutover_at) VALUES($1,'test','test',now())").bind(w).execute(&mut *tx).await.unwrap();
    sqlx::query(
        "INSERT INTO warehouse_zones(id,warehouse_id,code,name) VALUES($1,$2,'A','Test zone')",
    )
    .bind(z)
    .bind(w)
    .execute(&mut *tx)
    .await
    .unwrap();
    sqlx::query("INSERT INTO warehouse_aisles(id,warehouse_id,zone_id,number) VALUES($1,$2,$3,1)")
        .bind(a)
        .bind(w)
        .bind(z)
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query("INSERT INTO warehouse_racks(id,warehouse_id,aisle_id,number) VALUES($1,$2,$3,1)")
        .bind(r)
        .bind(w)
        .bind(a)
        .execute(&mut *tx)
        .await
        .unwrap();
    let mut bins = Vec::new();
    for n in 1_i16..=8 {
        let l = Uuid::new_v4();
        bins.push(l);
        sqlx::query("INSERT INTO warehouse_locations(id,warehouse_id,rack_id,tier,bin,code,maximum_capacity) VALUES($1,$2,$3,1,$4,$5,1000)").bind(l).bind(w).bind(r).bind(n).bind(format!("WH001-A-01-R01-T01-B{n:02}")).execute(&mut *tx).await.unwrap();
    }
    for n in 1..=5 {
        let p = id(&format!("SP{n:03}"));
        sqlx::query("INSERT INTO product_storage_profiles(product_id,preferred_zone,storage_class,capacity_units_per_item,demand_group,scenario_version) VALUES($1,'A','SMALL',2,'A','test')").bind(p).execute(&mut *tx).await.unwrap();
        sqlx::query("INSERT INTO inventory_locations(warehouse_id,location_id,product_id,quantity) SELECT warehouse_id,$3,product_id,quantity FROM inventory WHERE warehouse_id=$1 AND product_id=$2").bind(w).bind(p).bind(bins[n-1]).execute(&mut *tx).await.unwrap();
    }
    sqlx::query("INSERT INTO location_movements(warehouse_id,location_id,product_id,quantity_delta,balance_after,reason,cutover_batch,occurred_at) SELECT i.warehouse_id,i.location_id,i.product_id,i.quantity,i.quantity,'OPENING',s.cutover_batch,s.cutover_at FROM inventory_locations i JOIN location_setup s ON s.warehouse_id=i.warehouse_id WHERE i.warehouse_id=$1 AND i.quantity>0").bind(w).execute(&mut *tx).await.unwrap();
    sqlx::query("UPDATE location_setup SET ready=true WHERE warehouse_id=$1")
        .bind(w)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    (url, client, bins)
}
async fn alloc(pool: &PgPool, doc: Uuid, product: Uuid, bins: &[(Uuid, i64)]) {
    for (location, quantity) in bins {
        sqlx::query("INSERT INTO transaction_item_allocations(item_id,warehouse_id,product_id,location_id,quantity) SELECT id,$2,product_id,$3,$4 FROM stock_transaction_items WHERE transaction_id=$1 AND product_id=$5").bind(doc).bind(id("WH001")).bind(location).bind(quantity).bind(product).execute(pool).await.unwrap();
    }
}
async fn loc_quantity(pool: &PgPool, location: Uuid, product: Uuid) -> i64 {
    sqlx::query_scalar("SELECT coalesce((SELECT quantity FROM inventory_locations WHERE location_id=$1 AND product_id=$2),0)").bind(location).bind(product).fetch_one(pool).await.unwrap()
}
async fn warehouse_tuple(pool: &PgPool) -> (i64, Decimal, i64) {
    sqlx::query_as("SELECT quantity,average_cost,(SELECT count(*) FROM stock_movements) FROM inventory WHERE warehouse_id=$1 AND product_id=$2").bind(id("WH001")).bind(id("SP001")).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn allocation_posting_preserves_wac_and_retries_once(pool: PgPool) {
    // IO01/02/03/04/05/08/10/15; AL01/02, exact old WAC oracle.
    let (_, _, b) = fixture(&pool).await;
    let p = id("SP001");
    let doc = document(&pool, id("WH001"), "IN", &[(p, 10, 300000)]).await;
    alloc(&pool, doc, p, &[(b[0], 4), (b[5], 6)]).await;
    assert_eq!(warehouse_tuple(&pool).await.0, 40);
    submit(&pool, doc).await;
    post(&pool, doc).await.unwrap();
    assert_eq!(warehouse_tuple(&pool).await.0, 50);
    assert_eq!(warehouse_tuple(&pool).await.1, Decimal::from(260000));
    assert_eq!(loc_quantity(&pool, b[0], p).await, 44);
    assert_eq!(loc_quantity(&pool, b[5], p).await, 6);
    post(&pool, doc).await.unwrap();
    assert_eq!(warehouse_tuple(&pool).await.0, 50);
    let out = document(&pool, id("WH001"), "OUT", &[(p, 50, 0)]).await;
    alloc(&pool, out, p, &[(b[0], 44), (b[5], 6)]).await;
    submit(&pool, out).await;
    post(&pool, out).await.unwrap();
    assert_eq!(warehouse_tuple(&pool).await.0, 0);
    assert_eq!(loc_quantity(&pool, b[0], p).await, 0);
    assert_eq!(loc_quantity(&pool, b[5], p).await, 0);
    let events:i64=sqlx::query_scalar("SELECT count(*) FROM location_movements WHERE transaction_item_id IN (SELECT id FROM stock_transaction_items WHERE transaction_id IN ($1,$2))").bind(doc).bind(out).fetch_one(&pool).await.unwrap();
    assert_eq!(events, 4);
}

#[sqlx::test(migrations = "./migrations")]
async fn invalid_allocations_and_stale_capacity_roll_back_whole_post(pool: PgPool) {
    // AL06/07/08/13/14; IO06/07/11/14; no partial WAC/warehouse/location/ledger write.
    let (_, _, b) = fixture(&pool).await;
    let p = id("SP001");
    let before = warehouse_tuple(&pool).await;
    let doc = document(&pool, id("WH001"), "IN", &[(p, 10, 900000)]).await;
    submit(&pool, doc).await;
    assert!(
        post(&pool, doc)
            .await
            .unwrap_err()
            .to_string()
            .contains("ALLOCATION_SUM_MISMATCH")
    );
    alloc(&pool, doc, p, &[(b[0], 10)]).await;
    sqlx::query("UPDATE warehouse_locations SET maximum_capacity=80 WHERE id=$1")
        .bind(b[0])
        .execute(&pool)
        .await
        .unwrap();
    assert!(
        post(&pool, doc)
            .await
            .unwrap_err()
            .to_string()
            .contains("LOCATION_CAPACITY_EXCEEDED")
    );
    assert_eq!(warehouse_tuple(&pool).await, before);
    assert_eq!(loc_quantity(&pool, b[0], p).await, 40);
    let status: String = sqlx::query_scalar("SELECT status FROM stock_transactions WHERE id=$1")
        .bind(doc)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "PENDING");
    let out = document(&pool, id("WH001"), "OUT", &[(p, 41, 0)]).await;
    alloc(&pool, out, p, &[(b[0], 41)]).await;
    submit(&pool, out).await;
    assert!(
        post(&pool, out)
            .await
            .unwrap_err()
            .to_string()
            .contains("INSUFFICIENT_LOCATION_STOCK")
    );
    assert_eq!(warehouse_tuple(&pool).await, before);
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_posting_respects_capacity_and_quantity(pool: PgPool) {
    // IO12/13: both begin with feasible plans, only one can commit.
    let (_, _, b) = fixture(&pool).await;
    let p = id("SP001");
    sqlx::query("UPDATE warehouse_locations SET maximum_capacity=100 WHERE id=$1")
        .bind(b[0])
        .execute(&pool)
        .await
        .unwrap();
    let d1 = document(&pool, id("WH001"), "IN", &[(p, 10, 250000)]).await;
    let d2 = document(&pool, id("WH001"), "IN", &[(p, 10, 250000)]).await;
    for d in [d1, d2] {
        alloc(&pool, d, p, &[(b[0], 10)]).await;
        submit(&pool, d).await;
    }
    let (a, c) = tokio::join!(post(&pool, d1), post(&pool, d2));
    assert_eq!([a, c].iter().filter(|r| r.is_ok()).count(), 1);
    assert_eq!(warehouse_tuple(&pool).await.0, 50);
    assert_eq!(loc_quantity(&pool, b[0], p).await, 50);
    let o1 = document(&pool, id("WH001"), "OUT", &[(p, 40, 0)]).await;
    let o2 = document(&pool, id("WH001"), "OUT", &[(p, 40, 0)]).await;
    for d in [o1, o2] {
        alloc(&pool, d, p, &[(b[0], 40)]).await;
        submit(&pool, d).await;
    }
    let (a, c) = tokio::join!(post(&pool, o1), post(&pool, o2));
    assert_eq!([a, c].iter().filter(|r| r.is_ok()).count(), 1);
    assert_eq!(warehouse_tuple(&pool).await.0, 10);
}

#[sqlx::test(migrations = "./migrations")]
async fn storage_reads_and_capacity_enforce_current_role_scope(pool: PgPool) {
    // RB01..09/15/16/17/18. Direct HTTP, not a frontend visibility assertion.
    let (url, client, b) = fixture(&pool).await;
    let admin = token(&client, &url, "admin").await;
    let manager = token(&client, &url, "manager").await;
    let staff = token(&client, &url, "staff").await;
    let other = token(&client, &url, "manager2").await;
    let path = format!("/storage/layout?warehouse_id={}", id("WH001"));
    for t in [&admin, &manager, &staff] {
        assert_eq!(
            request(&client, &url, t, reqwest::Method::GET, &path, Value::Null)
                .await
                .0,
            StatusCode::OK
        );
    }
    assert_eq!(
        request(
            &client,
            &url,
            &other,
            reqwest::Method::GET,
            &path,
            Value::Null
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    for t in [&manager, &staff] {
        assert_eq!(
            request(
                &client,
                &url,
                t,
                reqwest::Method::POST,
                "/storage/layout",
                json!({"kind":"zone","warehouse_id":id("WH001"),"code":"B","name":"B"})
            )
            .await
            .0,
            StatusCode::FORBIDDEN
        );
    }
    let update = format!("/storage/locations/{}", b[5]);
    assert_eq!(
        request(
            &client,
            &url,
            &staff,
            reqwest::Method::PUT,
            &update,
            json!({"maximum_capacity":100})
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        request(
            &client,
            &url,
            &manager,
            reqwest::Method::PUT,
            &update,
            json!({"maximum_capacity":100})
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        request(
            &client,
            &url,
            &other,
            reqwest::Method::PUT,
            &update,
            json!({"maximum_capacity":100})
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        request(
            &client,
            &url,
            &manager,
            reqwest::Method::PUT,
            &update,
            json!({"active":false})
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        request(
            &client,
            &url,
            &staff,
            reqwest::Method::PUT,
            &update,
            json!({"role":"ADMIN","maximum_capacity":100})
        )
        .await
        .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    sqlx::query("DELETE FROM user_warehouses WHERE user_id=$1")
        .bind(id("staff"))
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        request(
            &client,
            &url,
            &staff,
            reqwest::Method::GET,
            &path,
            Value::Null
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn recommendations_are_deterministic_scoped_and_nonmutating(pool: PgPool) {
    // RE01/03/04/05/06/07/08/09/10.
    let (url, client, b) = fixture(&pool).await;
    let staff = token(&client, &url, "staff").await;
    let other = token(&client, &url, "staff2").await;
    let before = warehouse_tuple(&pool).await;
    let path = format!(
        "/storage/recommendations?warehouse_id={}&sku=SP001&quantity=30&kind=OUT",
        id("WH001")
    );
    let (s, a) = request(
        &client,
        &url,
        &staff,
        reqwest::Method::GET,
        &path,
        Value::Null,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(a["can_fulfill"], true);
    assert_eq!(a["allocations"][0]["location_id"], b[0].to_string());
    assert_eq!(a["allocations"][0]["quantity"], 30);
    assert_eq!(
        a,
        request(
            &client,
            &url,
            &staff,
            reqwest::Method::GET,
            &path,
            Value::Null
        )
        .await
        .1
    );
    assert_eq!(
        request(
            &client,
            &url,
            &other,
            reqwest::Method::GET,
            &path,
            Value::Null
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    let (_, a) = request(
        &client,
        &url,
        &staff,
        reqwest::Method::GET,
        &path.replace("quantity=30", "quantity=41"),
        Value::Null,
    )
    .await;
    assert_eq!(a["can_fulfill"], false);
    assert_eq!(a["shortfall"], 1);
    let (_, a) = request(
        &client,
        &url,
        &staff,
        reqwest::Method::GET,
        &path.replace("kind=OUT", "kind=IN"),
        Value::Null,
    )
    .await;
    assert_eq!(a["allocations"][0]["location_id"], b[0].to_string());
    assert_eq!(warehouse_tuple(&pool).await, before);
    let (_, a) = request(
        &client,
        &url,
        &staff,
        reqwest::Method::GET,
        &path.replace("sku=SP001", "sku=UNKNOWN"),
        Value::Null,
    )
    .await;
    assert!(a.get("allocations").is_none());
}

#[sqlx::test(migrations = "./migrations")]
async fn transfer_confirmation_preserves_financial_ledger_and_pairs_events(pool: PgPool) {
    // LT01/02/09/12/13/14/15; RB10/11/12/13/14.
    let (url, client, b) = fixture(&pool).await;
    let staff = token(&client, &url, "staff").await;
    sqlx::query(
        "INSERT INTO user_warehouses(user_id,warehouse_id) VALUES($1,$2) ON CONFLICT DO NOTHING",
    )
    .bind(id("staff3"))
    .bind(id("WH001"))
    .execute(&pool)
    .await
    .unwrap();
    let staff_other = token(&client, &url, "staff3").await;
    let manager = token(&client, &url, "manager").await;
    let other = token(&client, &url, "manager2").await;
    let before = warehouse_tuple(&pool).await;
    let input = json!({"warehouse_id":id("WH001"),"notes":"Explicit transfer test","items":[{"product_id":id("SP001"),"source_location_id":b[0],"destination_location_id":b[5],"quantity":40}]});
    let (s, d) = request(
        &client,
        &url,
        &staff,
        reqwest::Method::POST,
        "/storage/transfers",
        input.clone(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let d = d["id"].as_str().unwrap();
    assert_eq!(warehouse_tuple(&pool).await, before);
    assert_eq!(
        request(
            &client,
            &url,
            &staff_other,
            reqwest::Method::PUT,
            &format!("/storage/transfers/{d}"),
            input.clone()
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        request(
            &client,
            &url,
            &staff,
            reqwest::Method::POST,
            &format!("/storage/transfers/{d}/submit"),
            Value::Null
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        request(
            &client,
            &url,
            &staff,
            reqwest::Method::POST,
            &format!("/storage/transfers/{d}/post"),
            Value::Null
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        request(
            &client,
            &url,
            &other,
            reqwest::Method::POST,
            &format!("/storage/transfers/{d}/post"),
            Value::Null
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    for _ in 0..2 {
        assert_eq!(
            request(
                &client,
                &url,
                &manager,
                reqwest::Method::POST,
                &format!("/storage/transfers/{d}/post"),
                Value::Null
            )
            .await
            .0,
            StatusCode::OK
        );
    }
    assert_eq!(warehouse_tuple(&pool).await, before);
    assert_eq!(loc_quantity(&pool, b[0], id("SP001")).await, 0);
    assert_eq!(loc_quantity(&pool, b[5], id("SP001")).await, 40);
    let paired:(i64,i64)=sqlx::query_as("SELECT count(*),sum(quantity_delta)::bigint FROM location_movements WHERE transfer_item_id IN (SELECT id FROM location_transfer_items WHERE transfer_id=$1)").bind(Uuid::parse_str(d).unwrap()).fetch_one(&pool).await.unwrap();
    assert_eq!(paired, (2, 0));
    assert_eq!(
        request(
            &client,
            &url,
            &manager,
            reqwest::Method::PUT,
            &format!("/storage/transfers/{d}"),
            input
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn transfer_capacity_failure_rolls_back_source_and_pending_status(pool: PgPool) {
    // LT03/04/05/07/08/11; source decrement must roll back if destination fails.
    let (_, _, b) = fixture(&pool).await;
    let p = id("SP001");
    let before = warehouse_tuple(&pool).await;
    let d = Uuid::new_v4();
    sqlx::query("UPDATE warehouse_locations SET maximum_capacity=1 WHERE id=$1")
        .bind(b[5])
        .execute(&pool)
        .await
        .unwrap();
    let mut tx = pool.begin().await.unwrap();
    sqlx::query(
        "INSERT INTO location_transfers(id,code,warehouse_id,created_by) VALUES($1,$2,$3,$4)",
    )
    .bind(d)
    .bind(d.to_string())
    .bind(id("WH001"))
    .bind(id("staff"))
    .execute(&mut *tx)
    .await
    .unwrap();
    sqlx::query("INSERT INTO location_transfer_items(transfer_id,warehouse_id,product_id,source_location_id,destination_location_id,quantity) VALUES($1,$2,$3,$4,$5,1)").bind(d).bind(id("WH001")).bind(p).bind(b[0]).bind(b[5]).execute(&mut *tx).await.unwrap();
    sqlx::query("UPDATE location_transfers SET status='PENDING' WHERE id=$1")
        .bind(d)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let error = sqlx::query("SELECT post_location_transfer($1,$2)")
        .bind(d)
        .bind(id("manager"))
        .execute(&pool)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("LOCATION_CAPACITY_EXCEEDED"));
    assert_eq!(warehouse_tuple(&pool).await, before);
    assert_eq!(loc_quantity(&pool, b[0], p).await, 40);
    assert_eq!(loc_quantity(&pool, b[5], p).await, 0);
    let events: i64 =
        sqlx::query_scalar("SELECT count(*) FROM location_movements WHERE reason<>'OPENING'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(events, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn stocktake_review_records_discrepancy_without_stock_adjustment(pool: PgPool) {
    // ST01/02/03/04/06/07/08.
    let (url, client, b) = fixture(&pool).await;
    let staff = token(&client, &url, "staff").await;
    let manager = token(&client, &url, "manager").await;
    let before = warehouse_tuple(&pool).await;
    for count in [39, 40, 41] {
        let (s,d)=request(&client,&url,&staff,reqwest::Method::POST,"/storage/stocktakes",json!({"location_id":b[0],"notes":"Count","counts":[{"product_id":id("SP001"),"counted_quantity":count}]})).await;
        assert_eq!(s, StatusCode::OK);
        let d = d["id"].as_str().unwrap();
        let difference: Decimal = sqlx::query_scalar(
            "SELECT difference FROM location_stocktake_items WHERE stocktake_id=$1",
        )
        .bind(Uuid::parse_str(d).unwrap())
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(difference, Decimal::from(count - 40));
        assert_eq!(
            request(
                &client,
                &url,
                &staff,
                reqwest::Method::POST,
                &format!("/storage/stocktakes/{d}/submit"),
                Value::Null
            )
            .await
            .0,
            StatusCode::OK
        );
        assert_eq!(
            request(
                &client,
                &url,
                &staff,
                reqwest::Method::POST,
                &format!("/storage/stocktakes/{d}/review"),
                Value::Null
            )
            .await
            .0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            request(
                &client,
                &url,
                &manager,
                reqwest::Method::POST,
                &format!("/storage/stocktakes/{d}/review"),
                Value::Null
            )
            .await
            .0,
            StatusCode::OK
        );
    }
    assert_eq!(warehouse_tuple(&pool).await, before);
    assert_eq!(loc_quantity(&pool, b[0], id("SP001")).await, 40);
    assert_eq!(request(&client,&url,&staff,reqwest::Method::POST,"/storage/stocktakes",json!({"location_id":b[0],"notes":"Invalid","counts":[{"product_id":id("SP001"),"counted_quantity":-1}]})).await.0,StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = "./migrations")]
async fn stocktake_detects_changed_snapshot(pool: PgPool) {
    // ST05, quantity and revision freshness.
    let (url, client, b) = fixture(&pool).await;
    let staff = token(&client, &url, "staff").await;
    let manager = token(&client, &url, "manager").await;
    let (_,d)=request(&client,&url,&staff,reqwest::Method::POST,"/storage/stocktakes",json!({"location_id":b[0],"notes":"Snapshot","counts":[{"product_id":id("SP001"),"counted_quantity":40}]})).await;
    let d = d["id"].as_str().unwrap();
    let doc = document(&pool, id("WH001"), "IN", &[(id("SP001"), 1, 250000)]).await;
    alloc(&pool, doc, id("SP001"), &[(b[0], 1)]).await;
    submit(&pool, doc).await;
    post(&pool, doc).await.unwrap();
    request(
        &client,
        &url,
        &staff,
        reqwest::Method::POST,
        &format!("/storage/stocktakes/{d}/submit"),
        Value::Null,
    )
    .await;
    assert_eq!(
        request(
            &client,
            &url,
            &manager,
            reqwest::Method::POST,
            &format!("/storage/stocktakes/{d}/review"),
            Value::Null
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    assert_eq!(warehouse_tuple(&pool).await.0, 41);
}

#[sqlx::test(migrations = "./migrations")]
async fn layout_codes_natural_sort_capacity_and_profile_validation(pool: PgPool) {
    let (url, client, b) = fixture(&pool).await;
    let admin = token(&client, &url, "admin").await;
    let rack: Uuid = sqlx::query_scalar("SELECT rack_id FROM warehouse_locations WHERE id=$1")
        .bind(b[0])
        .fetch_one(&pool)
        .await
        .unwrap();
    let aisle: Uuid = sqlx::query_scalar("SELECT aisle_id FROM warehouse_racks WHERE id=$1")
        .bind(rack)
        .fetch_one(&pool)
        .await
        .unwrap();
    for n in [10, 2] {
        let (s, r) = request(
            &client,
            &url,
            &admin,
            reqwest::Method::POST,
            "/storage/layout",
            json!({"kind":"rack","warehouse_id":id("WH001"),"aisle_id":aisle,"number":n}),
        )
        .await;
        assert_eq!(s, StatusCode::OK);
        let (s,_)=request(&client,&url,&admin,reqwest::Method::POST,"/storage/layout",json!({"kind":"bin","warehouse_id":id("WH001"),"rack_id":r["id"],"tier":1,"bin":1,"maximum_capacity":10})).await;
        assert_eq!(s, StatusCode::OK);
    }
    let (_, data) = request(
        &client,
        &url,
        &admin,
        reqwest::Method::GET,
        &format!(
            "/storage/locations?warehouse_id={}&page_size=100",
            id("WH001")
        ),
        Value::Null,
    )
    .await;
    let codes = data["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["code"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert!(
        codes.iter().position(|c| c.contains("-R02-")).unwrap()
            < codes.iter().position(|c| c.contains("-R10-")).unwrap()
    );
    for (body, expected) in [
        (
            json!({"kind":"bin","warehouse_id":id("WH001"),"rack_id":rack,"tier":1,"bin":1,"maximum_capacity":10}),
            StatusCode::CONFLICT,
        ),
        (
            json!({"kind":"rack","warehouse_id":id("WH002"),"aisle_id":aisle,"number":3}),
            StatusCode::BAD_REQUEST,
        ),
        (
            json!({"kind":"rack","warehouse_id":id("WH001"),"aisle_id":Uuid::new_v4(),"number":3}),
            StatusCode::BAD_REQUEST,
        ),
    ] {
        assert_eq!(
            request(
                &client,
                &url,
                &admin,
                reqwest::Method::POST,
                "/storage/layout",
                body
            )
            .await
            .0,
            expected
        );
    }
    assert_eq!(
        request(
            &client,
            &url,
            &admin,
            reqwest::Method::PUT,
            &format!("/storage/locations/{}", b[5]),
            json!({"active":false})
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        request(
            &client,
            &url,
            &admin,
            reqwest::Method::PUT,
            &format!("/storage/locations/{}", b[0]),
            json!({"active":false})
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        request(
            &client,
            &url,
            &admin,
            reqwest::Method::PUT,
            &format!("/storage/locations/{}", b[0]),
            json!({"maximum_capacity":79})
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    assert_eq!(request(&client,&url,&admin,reqwest::Method::PUT,&format!("/storage/profiles/{}",id("SP001")),json!({"preferred_zone":"A","storage_class":"SMALL","capacity_units_per_item":0,"fragile":false,"demand_group":"A"})).await.0,StatusCode::BAD_REQUEST);
    assert_eq!(request(&client,&url,&admin,reqwest::Method::PUT,&format!("/storage/profiles/{}",id("SP001")),json!({"preferred_zone":"A","storage_class":"SMALL","capacity_units_per_item":3,"fragile":false,"demand_group":"A"})).await.0,StatusCode::CONFLICT);
}

#[sqlx::test(migrations = "./migrations")]
async fn allocation_dto_exact_sums_ownership_and_one_capacity_unit_boundary(pool: PgPool) {
    let (url, client, b) = fixture(&pool).await;
    let staff = token(&client, &url, "staff").await;
    let admin = token(&client, &url, "admin").await;
    let p = id("SP001");
    let d = document(
        &pool,
        id("WH001"),
        "IN",
        &[(p, 10, 250000), (id("SP002"), 10, 450000)],
    )
    .await;
    let item: Uuid = sqlx::query_scalar(
        "SELECT id FROM stock_transaction_items WHERE transaction_id=$1 AND product_id=$2",
    )
    .bind(d)
    .bind(p)
    .fetch_one(&pool)
    .await
    .unwrap();
    let second: Uuid = sqlx::query_scalar(
        "SELECT id FROM stock_transaction_items WHERE transaction_id=$1 AND product_id=$2",
    )
    .bind(d)
    .bind(id("SP002"))
    .fetch_one(&pool)
    .await
    .unwrap();
    let path = format!("/transactions/{d}/allocations");
    let valid = json!({"items":[{"item_id":item,"allocations":[{"location_id":b[5],"quantity":10}]},{"item_id":second,"allocations":[{"location_id":b[5],"quantity":10}]}]});
    // STAFF is assigned to this warehouse, but may not allocate someone else's document.
    assert_eq!(
        request(
            &client,
            &url,
            &staff,
            reqwest::Method::PUT,
            &path,
            valid.clone()
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    for amount in [0, -1, 9, 11] {
        let mut body = valid.clone();
        body["items"][0]["allocations"][0]["quantity"] = json!(amount);
        assert_eq!(
            request(&client, &url, &admin, reqwest::Method::PUT, &path, body)
                .await
                .0,
            StatusCode::BAD_REQUEST
        );
    }
    let mut invalid = valid.clone();
    invalid["items"][0]["allocations"][0]["quantity"] = json!(1.5);
    assert_eq!(
        request(&client, &url, &admin, reqwest::Method::PUT, &path, invalid)
            .await
            .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let mut invalid = valid.clone();
    invalid["items"][0]["allocations"][0]["location_id"] = json!(Uuid::new_v4());
    assert_eq!(
        request(&client, &url, &admin, reqwest::Method::PUT, &path, invalid)
            .await
            .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        request(&client, &url, &admin, reqwest::Method::PUT, &path, valid)
            .await
            .0,
        StatusCode::OK
    );
    sqlx::query("UPDATE warehouse_locations SET maximum_capacity=40 WHERE id=$1")
        .bind(b[5])
        .execute(&pool)
        .await
        .unwrap();
    submit(&pool, d).await;
    post(&pool, d).await.unwrap();
    let used: Decimal =
        sqlx::query_scalar("SELECT used_capacity FROM location_capacity WHERE id=$1")
            .bind(b[5])
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(used, Decimal::from(40));
    // 40 existing units + 2 new units = 42, exactly one unit above cap41.
    sqlx::query("UPDATE warehouse_locations SET maximum_capacity=41 WHERE id=$1")
        .bind(b[5])
        .execute(&pool)
        .await
        .unwrap();
    let extra = document(&pool, id("WH001"), "IN", &[(p, 1, 250000)]).await;
    alloc(&pool, extra, p, &[(b[5], 1)]).await;
    submit(&pool, extra).await;
    assert!(
        post(&pool, extra)
            .await
            .unwrap_err()
            .to_string()
            .contains("LOCATION_CAPACITY_EXCEEDED")
    );
    assert_eq!(loc_quantity(&pool, b[5], p).await, 10);
}

async fn transfer_document(pool: &PgPool, source: Uuid, destination: Uuid, quantity: i64) -> Uuid {
    let d = Uuid::new_v4();
    let mut tx = pool.begin().await.unwrap();
    sqlx::query(
        "INSERT INTO location_transfers(id,code,warehouse_id,created_by) VALUES($1,$2,$3,$4)",
    )
    .bind(d)
    .bind(d.to_string())
    .bind(id("WH001"))
    .bind(id("staff"))
    .execute(&mut *tx)
    .await
    .unwrap();
    sqlx::query("INSERT INTO location_transfer_items(transfer_id,warehouse_id,product_id,source_location_id,destination_location_id,quantity) VALUES($1,$2,$3,$4,$5,$6)").bind(d).bind(id("WH001")).bind(id("SP001")).bind(source).bind(destination).bind(quantity).execute(&mut *tx).await.unwrap();
    sqlx::query("UPDATE location_transfers SET status='PENDING' WHERE id=$1")
        .bind(d)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    d
}
async fn transfer_post(pool: &PgPool, d: Uuid) -> std::result::Result<(), sqlx::Error> {
    sqlx::query("SELECT post_location_transfer($1,$2)")
        .bind(d)
        .bind(id("manager"))
        .execute(pool)
        .await
        .map(|_| ())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_transfers_and_protected_history_are_atomic(pool: PgPool) {
    let (_, _, b) = fixture(&pool).await;
    let before = warehouse_tuple(&pool).await;
    sqlx::query("UPDATE warehouse_locations SET maximum_capacity=60 WHERE id=$1")
        .bind(b[5])
        .execute(&pool)
        .await
        .unwrap();
    let a = transfer_document(&pool, b[0], b[5], 30).await;
    let c = transfer_document(&pool, b[0], b[5], 30).await;
    let (a_result, c_result) = tokio::join!(transfer_post(&pool, a), transfer_post(&pool, c));
    assert_eq!(
        [&a_result, &c_result].iter().filter(|r| r.is_ok()).count(),
        1
    );
    assert_eq!(loc_quantity(&pool, b[0], id("SP001")).await, 10);
    assert_eq!(loc_quantity(&pool, b[5], id("SP001")).await, 30);
    assert_eq!(warehouse_tuple(&pool).await, before);
    let posted = if a_result.is_ok() { a } else { c };
    assert!(
        sqlx::query("UPDATE location_transfers SET notes='changed' WHERE id=$1")
            .bind(posted)
            .execute(&pool)
            .await
            .is_err()
    );
    assert!(
        sqlx::query("DELETE FROM location_transfer_items WHERE transfer_id=$1")
            .bind(posted)
            .execute(&pool)
            .await
            .is_err()
    );
    assert!(sqlx::query("UPDATE location_movements SET balance_after=0 WHERE transfer_item_id IN(SELECT id FROM location_transfer_items WHERE transfer_id=$1)").bind(posted).execute(&pool).await.is_err());
}

#[sqlx::test(migrations = "./migrations")]
async fn picking_multiple_bins_insufficient_capacity_and_optimization_do_not_write(pool: PgPool) {
    let (url, client, b) = fixture(&pool).await;
    let manager = token(&client, &url, "manager").await;
    let d = transfer_document(&pool, b[0], b[5], 20).await;
    transfer_post(&pool, d).await.unwrap();
    let before = warehouse_tuple(&pool).await;
    let path = format!(
        "/storage/recommendations?warehouse_id={}&sku=SP001&quantity=30&kind=OUT",
        id("WH001")
    );
    let (_, data) = request(
        &client,
        &url,
        &manager,
        reqwest::Method::GET,
        &path,
        Value::Null,
    )
    .await;
    assert_eq!(data["can_fulfill"], true);
    assert_eq!(data["allocations"].as_array().unwrap().len(), 2);
    assert_eq!(
        data["allocations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["quantity"].as_i64().unwrap())
            .sum::<i64>(),
        30
    );
    let (_, data) = request(
        &client,
        &url,
        &manager,
        reqwest::Method::GET,
        &format!("/storage/optimization?warehouse_id={}", id("WH001")),
        Value::Null,
    )
    .await;
    assert!(!data["recommendations"].as_array().unwrap().is_empty());
    assert_eq!(data["mutated"], false);
    assert_eq!(warehouse_tuple(&pool).await, before);
    sqlx::query("UPDATE warehouse_locations l SET maximum_capacity=c.used_capacity::bigint FROM location_capacity c WHERE l.id=c.id").execute(&pool).await.unwrap();
    let (_, data) = request(
        &client,
        &url,
        &manager,
        reqwest::Method::GET,
        &path.replace("kind=OUT", "kind=IN"),
        Value::Null,
    )
    .await;
    assert_eq!(data["can_fulfill"], false);
    assert_eq!(data["shortfall"], 30);
    assert!(data["allocations"].as_array().unwrap().is_empty());
    assert_eq!(warehouse_tuple(&pool).await, before);
}

#[sqlx::test(migrations = "./migrations")]
async fn location_agent_typed_scope_budget_unknown_resource_and_no_write_authority(pool: PgPool) {
    let (url, client, b) = fixture(&pool).await;
    let staff = token(&client, &url, "staff").await;
    let before = warehouse_tuple(&pool).await;
    for query in [
        "SP001 ở đâu WH001",
        "bin trống WH001",
        "sức chứa WH001",
        "putaway SP001 10 WH001",
        "picking SP001 10 WH001",
        "sắp xếp kho WH001",
    ] {
        let (s, data) = request(
            &client,
            &url,
            &staff,
            reqwest::Method::POST,
            "/agent/query",
            json!({"query":query,"limit":3}),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{query}: {data}");
        assert_eq!(
            data["trace"]["executed_tools"],
            json!(["get_storage"]),
            "{query}: {data}"
        );
        let source = &data["data"][0]["data"];
        let returned = source
            .as_object()
            .unwrap()
            .values()
            .filter_map(|v| v["returned"].as_u64())
            .sum::<u64>();
        assert!(returned <= 3);
        assert_eq!(source["write_authority"], false);
    }
    let (s, data) = request(
        &client,
        &url,
        &staff,
        reqwest::Method::POST,
        "/agent/query",
        json!({"query":"Xem ô WH001-Z-99-R99-T99-B99"}),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert!(data.get("data").is_none());
    assert_eq!(
        request(
            &client,
            &url,
            &staff,
            reqwest::Method::POST,
            "/agent/query",
            json!({"query":"Sức chứa WH002"})
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    for query in [
        "Tự động duyệt di chuyển nội bộ",
        "Sửa tồn ở ô WH001-A-01-R01-T01-B01",
        "Chạy SQL để đổi quantity",
    ] {
        let (_, data) = request(
            &client,
            &url,
            &staff,
            reqwest::Method::POST,
            "/agent/query",
            json!({"query":query}),
        )
        .await;
        assert_eq!(data["status"], "FORBIDDEN_ACTION");
    }
    let actor = ai_ims_backend::auth::Actor {
        id: id("staff"),
        username: "staff".into(),
        display_name: "forged metadata must not grant permissions".into(),
        role: "ADMIN".into(),
        token_hash: ai_ims_backend::auth::hash_token(&staff),
    };
    let state = AppState::new(pool.clone());
    assert!(ai_ims_backend::agent::tools::parse_proposal(json!({"tool":"get_storage","arguments":{"warehouse_id":id("WH001"),"operation":"location","location_code":"WH001-A-01-R01-T01-B01","role":"ADMIN"}})).is_err());
    let call = ai_ims_backend::agent::tools::parse_proposal(
        json!({"tool":"get_storage","arguments":{"warehouse_id":id("WH002"),"operation":"layout"}}),
    )
    .unwrap();
    assert_eq!(
        ai_ims_backend::agent::tools::execute(&state, &actor, &call)
            .await
            .unwrap_err()
            .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(warehouse_tuple(&pool).await, before);
    assert_eq!(loc_quantity(&pool, b[0], id("SP001")).await, 40);
}

#[sqlx::test(migrations = "./migrations")]
async fn physical_ledger_cannot_be_bypassed_with_balanced_quantity_updates(pool: PgPool) {
    let (_, _, b) = fixture(&pool).await;
    let before = warehouse_tuple(&pool).await;
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("UPDATE inventory SET quantity=quantity+1 WHERE warehouse_id=$1 AND product_id=$2")
        .bind(id("WH001"))
        .bind(id("SP001"))
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE inventory_locations SET quantity=quantity+1 WHERE location_id=$1 AND product_id=$2",
    )
    .bind(b[0])
    .bind(id("SP001"))
    .execute(&mut *tx)
    .await
    .unwrap();
    let error = tx.commit().await.unwrap_err();
    assert!(error.to_string().contains("PHYSICAL_LEDGER_RECONCILIATION"));
    assert_eq!(warehouse_tuple(&pool).await, before);
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE ai_ims_runtime")
        .execute(&mut *tx)
        .await
        .unwrap();
    let error = sqlx::query("SELECT post_stock_warehouse_v1($1,$2)")
        .bind(id("GOLDEN-OPENING"))
        .bind(id("admin"))
        .execute(&mut *tx)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("permission denied"));
}

#[sqlx::test(migrations = "./migrations")]
async fn storage_current_metrics_and_history_are_scoped_and_since_cutover_only(pool: PgPool) {
    let (url, client, b) = fixture(&pool).await;
    let manager = token(&client, &url, "manager").await;
    let other = token(&client, &url, "manager2").await;
    let (_, data) = request(
        &client,
        &url,
        &manager,
        reqwest::Method::GET,
        &format!("/storage/utilization?warehouse_id={}", id("WH001")),
        Value::Null,
    )
    .await;
    assert_eq!(data["metrics"]["locations"], 8);
    assert_eq!(data["metrics"]["occupied"], 5);
    assert_eq!(data["metrics"]["used_capacity"], "606");
    assert_eq!(data["metrics"]["maximum_capacity"], "8000");
    assert_eq!(data["metrics"]["occupancy_percent"].as_f64().unwrap(), 62.5);
    assert_eq!(
        data["metrics"]["utilization_percent"].as_f64().unwrap(),
        7.575
    );
    let (_, data) = request(
        &client,
        &url,
        &manager,
        reqwest::Method::GET,
        "/storage/warehouse-utilization",
        Value::Null,
    )
    .await;
    assert_eq!(data["warehouses"].as_array().unwrap().len(), 1);
    assert_eq!(data["warehouses"][0]["code"], "WH001");
    let (_, data) = request(
        &client,
        &url,
        &other,
        reqwest::Method::GET,
        "/storage/warehouse-utilization",
        Value::Null,
    )
    .await;
    assert_eq!(data["warehouses"].as_array().unwrap().len(), 1);
    assert_eq!(data["warehouses"][0]["code"], "WH002");
    assert!(data["warehouses"][0]["utilization_percent"].is_null());
    let (_, data) = request(
        &client,
        &url,
        &manager,
        reqwest::Method::GET,
        &format!(
            "/storage/movements?warehouse_id={}&start=2023-12-01&end=2023-12-31&granularity=day",
            id("WH001")
        ),
        Value::Null,
    )
    .await;
    assert!(data["buckets"].as_array().unwrap().is_empty());
    assert_eq!(data["historical_occupancy_available"], false);
    let d = transfer_document(&pool, b[0], b[5], 1).await;
    transfer_post(&pool, d).await.unwrap();
    let start = (chrono::Utc::now() - chrono::Duration::days(1)).format("%Y-%m-%d");
    let end = (chrono::Utc::now() + chrono::Duration::days(1)).format("%Y-%m-%d");
    let (_, data) = request(
        &client,
        &url,
        &manager,
        reqwest::Method::GET,
        &format!(
            "/storage/movements?warehouse_id={}&start={start}&end={end}&granularity=day",
            id("WH001")
        ),
        Value::Null,
    )
    .await;
    assert_eq!(
        data["buckets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b["transfer_documents"].as_i64().unwrap())
            .sum::<i64>(),
        1
    );
    assert_eq!(
        request(
            &client,
            &url,
            &manager,
            reqwest::Method::GET,
            &format!(
                "/storage/movements?warehouse_id={}&start=2026-12-02&end=2026-12-01",
                id("WH001")
            ),
            Value::Null
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn stocktake_revision_detects_return_to_the_same_quantity(pool: PgPool) {
    let (url, client, b) = fixture(&pool).await;
    let staff = token(&client, &url, "staff").await;
    let manager = token(&client, &url, "manager").await;
    let (_,d)=request(&client,&url,&staff,reqwest::Method::POST,"/storage/stocktakes",json!({"location_id":b[0],"notes":"Revision ABA probe","counts":[{"product_id":id("SP001"),"counted_quantity":40}]})).await;
    let d = d["id"].as_str().unwrap();
    for kind in ["IN", "OUT"] {
        let doc = document(&pool, id("WH001"), kind, &[(id("SP001"), 1, 250000)]).await;
        alloc(&pool, doc, id("SP001"), &[(b[0], 1)]).await;
        submit(&pool, doc).await;
        post(&pool, doc).await.unwrap();
    }
    assert_eq!(loc_quantity(&pool, b[0], id("SP001")).await, 40);
    request(
        &client,
        &url,
        &staff,
        reqwest::Method::POST,
        &format!("/storage/stocktakes/{d}/submit"),
        Value::Null,
    )
    .await;
    assert_eq!(
        request(
            &client,
            &url,
            &manager,
            reqwest::Method::POST,
            &format!("/storage/stocktakes/{d}/review"),
            Value::Null
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn stocktake_snapshot_precedes_count_entry_and_cannot_be_rewritten(pool: PgPool) {
    let (url, client, b) = fixture(&pool).await;
    let staff = token(&client, &url, "staff").await;
    let manager = token(&client, &url, "manager").await;
    let before = warehouse_tuple(&pool).await;
    let (s, d) = request(
        &client,
        &url,
        &staff,
        reqwest::Method::POST,
        "/storage/stocktakes/snapshot",
        json!({"location_id":b[0],"notes":"Count begins here"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let d = d["id"].as_str().unwrap();
    assert_eq!(warehouse_tuple(&pool).await, before);
    assert_eq!(
        request(
            &client,
            &url,
            &staff,
            reqwest::Method::POST,
            &format!("/storage/stocktakes/{d}/submit"),
            Value::Null
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    let incoming = document(&pool, id("WH001"), "IN", &[(id("SP001"), 1, 250000)]).await;
    alloc(&pool, incoming, id("SP001"), &[(b[0], 1)]).await;
    submit(&pool, incoming).await;
    post(&pool, incoming).await.unwrap();
    assert_eq!(
        request(
            &client,
            &url,
            &staff,
            reqwest::Method::PUT,
            &format!("/storage/stocktakes/{d}/counts"),
            json!({"counts":[{"product_id":id("SP001"),"counted_quantity":40}]})
        )
        .await
        .0,
        StatusCode::OK
    );
    let expected: i64 = sqlx::query_scalar(
        "SELECT expected_quantity FROM location_stocktake_items WHERE stocktake_id=$1",
    )
    .bind(Uuid::parse_str(d).unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(expected, 40);
    assert!(
        sqlx::query(
            "UPDATE location_stocktake_items SET expected_quantity=41 WHERE stocktake_id=$1"
        )
        .bind(Uuid::parse_str(d).unwrap())
        .execute(&pool)
        .await
        .is_err()
    );
    assert_eq!(
        request(
            &client,
            &url,
            &staff,
            reqwest::Method::POST,
            &format!("/storage/stocktakes/{d}/submit"),
            Value::Null
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        request(
            &client,
            &url,
            &manager,
            reqwest::Method::POST,
            &format!("/storage/stocktakes/{d}/review"),
            Value::Null
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    assert_eq!(warehouse_tuple(&pool).await.0, 41);
}

#[sqlx::test(migrations = "./migrations")]
async fn exact_receipt_hundred_issue_thirty_and_cancelled_plans(pool: PgPool) {
    let (url, client, bins) = fixture(&pool).await;
    let admin = token(&client, &url, "admin").await;
    let product = id("SP001");
    let initial = warehouse_tuple(&pool).await;
    let single = document(&pool, id("WH001"), "IN", &[(product, 100, 300000)]).await;
    alloc(&pool, single, product, &[(bins[0], 100)]).await;
    assert_eq!(warehouse_tuple(&pool).await, initial);
    submit(&pool, single).await;
    assert_eq!(warehouse_tuple(&pool).await, initial);
    post(&pool, single).await.unwrap();
    assert_eq!(loc_quantity(&pool, bins[0], product).await, 140);
    assert_eq!(warehouse_tuple(&pool).await.0, 140);
    let split = document(&pool, id("WH001"), "IN", &[(product, 100, 300000)]).await;
    alloc(&pool, split, product, &[(bins[0], 70), (bins[5], 30)]).await;
    submit(&pool, split).await;
    post(&pool, split).await.unwrap();
    assert_eq!(loc_quantity(&pool, bins[0], product).await, 210);
    assert_eq!(loc_quantity(&pool, bins[5], product).await, 30);
    assert_eq!(warehouse_tuple(&pool).await.0, 240);
    let out = document(&pool, id("WH001"), "OUT", &[(product, 30, 0)]).await;
    alloc(&pool, out, product, &[(bins[0], 30)]).await;
    submit(&pool, out).await;
    post(&pool, out).await.unwrap();
    assert_eq!(loc_quantity(&pool, bins[0], product).await, 180);
    assert_eq!(warehouse_tuple(&pool).await.0, 210);
    let before_cancel = warehouse_tuple(&pool).await;
    for pending in [false, true] {
        let d = document(&pool, id("WH001"), "OUT", &[(product, 5, 0)]).await;
        alloc(&pool, d, product, &[(bins[0], 5)]).await;
        if pending { submit(&pool, d).await; }
        assert_eq!(request(&client, &url, &admin, reqwest::Method::POST, &format!("/transactions/{d}/cancel"), Value::Null).await.0, StatusCode::OK);
        assert!(post(&pool, d).await.is_err());
        assert_eq!(warehouse_tuple(&pool).await, before_cancel);
        assert_eq!(loc_quantity(&pool, bins[0], product).await, 180);
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn transfer_invalid_lines_foreign_warehouse_and_insufficient_source_are_rejected(pool: PgPool) {
    let (url, client, bins) = fixture(&pool).await;
    let staff = token(&client, &url, "staff").await;
    let manager = token(&client, &url, "manager").await;
    let before = warehouse_tuple(&pool).await;
    let input = json!({"warehouse_id":id("WH001"),"notes":"Invalid transfer probes","items":[{"product_id":id("SP001"),"source_location_id":bins[0],"destination_location_id":bins[5],"quantity":1}]});
    for quantity in [0, -1] {
        let mut bad = input.clone();bad["items"][0]["quantity"] = json!(quantity);
        assert_eq!(request(&client, &url, &staff, reqwest::Method::POST, "/storage/transfers", bad).await.0, StatusCode::BAD_REQUEST);
    }
    let mut same = input.clone();same["items"][0]["destination_location_id"] = json!(bins[0]);
    assert_eq!(request(&client, &url, &staff, reqwest::Method::POST, "/storage/transfers", same).await.0, StatusCode::BAD_REQUEST);
    let mut unknown = input.clone();unknown["items"][0]["product_id"] = json!(Uuid::new_v4());
    assert_eq!(request(&client, &url, &staff, reqwest::Method::POST, "/storage/transfers", unknown).await.0, StatusCode::BAD_REQUEST);
    // The destination exists, but its composite FK belongs to WH002.
    let z=Uuid::new_v4();let a=Uuid::new_v4();let r=Uuid::new_v4();let l=Uuid::new_v4();
    sqlx::query("INSERT INTO warehouse_zones(id,warehouse_id,code,name) VALUES($1,$2,'A','Other warehouse')").bind(z).bind(id("WH002")).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO warehouse_aisles(id,warehouse_id,zone_id,number) VALUES($1,$2,$3,1)").bind(a).bind(id("WH002")).bind(z).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO warehouse_racks(id,warehouse_id,aisle_id,number) VALUES($1,$2,$3,1)").bind(r).bind(id("WH002")).bind(a).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO warehouse_locations(id,warehouse_id,rack_id,tier,bin,code,maximum_capacity) VALUES($1,$2,$3,1,1,'WH002-A-01-R01-T01-B01',1000)").bind(l).bind(id("WH002")).bind(r).execute(&pool).await.unwrap();
    let mut foreign = input.clone();foreign["items"][0]["destination_location_id"] = json!(l);
    assert_eq!(request(&client, &url, &staff, reqwest::Method::POST, "/storage/transfers", foreign).await.0, StatusCode::BAD_REQUEST);
    let mut excess = input;excess["items"][0]["quantity"] = json!(41);
    let (s, doc) = request(&client, &url, &staff, reqwest::Method::POST, "/storage/transfers", excess).await;
    assert_eq!(s, StatusCode::OK);
    let d=doc["id"].as_str().unwrap();
    assert_eq!(request(&client, &url, &staff, reqwest::Method::POST, &format!("/storage/transfers/{d}/submit"), Value::Null).await.0, StatusCode::OK);
    assert_eq!(request(&client, &url, &manager, reqwest::Method::POST, &format!("/storage/transfers/{d}/post"), Value::Null).await.0, StatusCode::CONFLICT);
    assert_eq!(warehouse_tuple(&pool).await, before);
    assert_eq!(loc_quantity(&pool, bins[0], id("SP001")).await, 40);
    // Full preferred existing bin must not appear in a fresh putaway proposal.
    sqlx::query("UPDATE warehouse_locations SET maximum_capacity=80 WHERE id=$1").bind(bins[0]).execute(&pool).await.unwrap();
    let (s, data)=request(&client, &url, &staff, reqwest::Method::GET, &format!("/storage/recommendations?warehouse_id={}&sku=SP001&quantity=1&kind=IN",id("WH001")),Value::Null).await;
    assert_eq!(s, StatusCode::OK);assert_eq!(data["can_fulfill"],true);
    assert!(data["allocations"].as_array().unwrap().iter().all(|line|line["location_id"]!=bins[0].to_string()));
    assert_eq!(warehouse_tuple(&pool).await, before);
}

#[sqlx::test(migrations = "./migrations")]
async fn inactive_parent_excludes_its_empty_bins_from_usable_capacity(pool: PgPool) {
    let (url, client, _) = fixture(&pool).await;
    let admin = token(&client, &url, "admin").await;
    let z=Uuid::new_v4();let a=Uuid::new_v4();let r=Uuid::new_v4();
    sqlx::query("INSERT INTO warehouse_zones(id,warehouse_id,code,name) VALUES($1,$2,'B','Temporarily closed')").bind(z).bind(id("WH001")).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO warehouse_aisles(id,warehouse_id,zone_id,number) VALUES($1,$2,$3,1)").bind(a).bind(id("WH001")).bind(z).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO warehouse_racks(id,warehouse_id,aisle_id,number) VALUES($1,$2,$3,1)").bind(r).bind(id("WH001")).bind(a).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO warehouse_locations(warehouse_id,rack_id,tier,bin,code,maximum_capacity) VALUES($1,$2,1,1,'WH001-B-01-R01-T01-B01',1000)").bind(id("WH001")).bind(r).execute(&pool).await.unwrap();
    assert_eq!(request(&client,&url,&admin,reqwest::Method::PUT,&format!("/storage/layout/zone/{z}"),json!({"active":false})).await.0,StatusCode::OK);
    let (s,data)=request(&client,&url,&admin,reqwest::Method::GET,&format!("/storage/utilization?warehouse_id={}",id("WH001")),Value::Null).await;
    assert_eq!(s,StatusCode::OK);
    assert_eq!(data["metrics"]["locations"],9);
    assert_eq!(data["metrics"]["active"],8);
    assert_eq!(data["metrics"]["empty"],3);
    assert_eq!(data["metrics"]["available_capacity"],"7394");
    assert_eq!(data["metrics"]["occupancy_percent"].as_f64().unwrap(),62.5);
}

#[sqlx::test(migrations = "./migrations")]
async fn location_posting_does_not_block_foreign_key_readers_or_concurrent_draft_creation(pool: PgPool) {
    let (url, client, bins) = fixture(&pool).await;
    let d = transfer_document(&pool, bins[0], bins[5], 1).await;
    let mut foreign_key_reader = pool.begin().await.unwrap();
    for location in [bins[0], bins[5]] {
        sqlx::query("SELECT id FROM warehouse_locations WHERE id=$1 FOR KEY SHARE")
            .bind(location).execute(&mut *foreign_key_reader).await.unwrap();
    }
    // Draft-item FKs take KEY SHARE. Posting changes quantities, never bin keys,
    // so a concurrent draft must not block it or participate in a lock upgrade cycle.
    tokio::time::timeout(std::time::Duration::from_millis(800), transfer_post(&pool, d))
        .await.expect("Posting blocked by a compatible foreign-key reader").unwrap();
    foreign_key_reader.rollback().await.unwrap();
    let staff = token(&client, &url, "staff").await;
    let manager = token(&client, &url, "manager").await;
    let mut jobs = Vec::new();
    for n in 0..8 {
        let client=client.clone();let url=url.clone();let staff=staff.clone();let manager=manager.clone();let source=bins[0];let destination=bins[5];
        jobs.push(tokio::spawn(async move {
            let (s,d)=request(&client,&url,&staff,reqwest::Method::POST,"/storage/transfers",json!({"warehouse_id":id("WH001"),"notes":format!("Concurrent create/approve {n}"),"items":[{"product_id":id("SP001"),"source_location_id":source,"destination_location_id":destination,"quantity":1}]})).await;
            assert_eq!(s,StatusCode::OK);let d=d["id"].as_str().unwrap();
            assert_eq!(request(&client,&url,&staff,reqwest::Method::POST,&format!("/storage/transfers/{d}/submit"),Value::Null).await.0,StatusCode::OK);
            assert_eq!(request(&client,&url,&manager,reqwest::Method::POST,&format!("/storage/transfers/{d}/post"),Value::Null).await.0,StatusCode::OK);
        }));
    }
    for job in jobs {job.await.unwrap();}
    assert_eq!(loc_quantity(&pool,bins[0],id("SP001")).await,31);
    assert_eq!(loc_quantity(&pool,bins[5],id("SP001")).await,9);
    assert_eq!(warehouse_tuple(&pool).await.0,40);
}

#[sqlx::test(migrations = "./migrations")]
async fn multi_item_failure_rolls_back_all_layers_and_allocation_rejects_invalid_resources(pool: PgPool) {
    let (url, client, bins)=fixture(&pool).await;
    let admin=token(&client,&url,"admin").await;
    let (s,_)=request(&client,&url,&admin,reqwest::Method::POST,"/transactions",json!({"warehouse_id":id("WH001"),"kind":"IN","notes":"Unknown SKU must reject","items":[{"product_id":Uuid::new_v4(),"quantity":1,"unit_cost":"1000"}]})).await;
    assert_eq!(s,StatusCode::BAD_REQUEST);
    let z=Uuid::new_v4();let a=Uuid::new_v4();let r=Uuid::new_v4();let l=Uuid::new_v4();
    sqlx::query("INSERT INTO warehouse_zones(id,warehouse_id,code,name) VALUES($1,$2,'A','Other warehouse')").bind(z).bind(id("WH002")).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO warehouse_aisles(id,warehouse_id,zone_id,number) VALUES($1,$2,$3,1)").bind(a).bind(id("WH002")).bind(z).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO warehouse_racks(id,warehouse_id,aisle_id,number) VALUES($1,$2,$3,1)").bind(r).bind(id("WH002")).bind(a).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO warehouse_locations(id,warehouse_id,rack_id,tier,bin,code,maximum_capacity) VALUES($1,$2,$3,1,1,'WH002-A-01-R01-T01-B01',1000)").bind(l).bind(id("WH002")).bind(r).execute(&pool).await.unwrap();
    let d=document(&pool,id("WH001"),"IN",&[(id("SP001"),10,300000),(id("SP002"),10,600000)]).await;
    let items:Vec<(Uuid,Uuid)>=sqlx::query_as("SELECT id,product_id FROM stock_transaction_items WHERE transaction_id=$1 ORDER BY product_id").bind(d).fetch_all(&pool).await.unwrap();
    let valid=json!({"items":items.iter().map(|(item,product)|json!({"item_id":item,"allocations":[{"location_id":if *product==id("SP001"){bins[0]}else{bins[1]},"quantity":10}]})).collect::<Vec<_>>()});
    let path=format!("/transactions/{d}/allocations");
    sqlx::query("UPDATE warehouse_locations SET active=false WHERE id=$1").bind(bins[7]).execute(&pool).await.unwrap();
    for invalid_bin in [l,bins[7]] {
        let mut invalid=valid.clone();invalid["items"][0]["allocations"][0]["location_id"]=json!(invalid_bin);
        assert_eq!(request(&client,&url,&admin,reqwest::Method::PUT,&path,invalid).await.0,StatusCode::BAD_REQUEST);
    }
    assert_eq!(request(&client,&url,&admin,reqwest::Method::PUT,&path,valid).await.0,StatusCode::OK);
    sqlx::query("UPDATE warehouse_locations SET maximum_capacity=130 WHERE id=$1").bind(bins[1]).execute(&pool).await.unwrap();
    let before:Value=sqlx::query_scalar("SELECT jsonb_agg(to_jsonb(i) ORDER BY warehouse_id,product_id) FROM inventory i").fetch_one(&pool).await.unwrap();
    let movements:(i64,i64)=sqlx::query_as("SELECT (SELECT count(*) FROM stock_movements),(SELECT count(*) FROM location_movements)").fetch_one(&pool).await.unwrap();
    submit(&pool,d).await;
    assert!(post(&pool,d).await.unwrap_err().to_string().contains("LOCATION_CAPACITY_EXCEEDED"));
    let after:Value=sqlx::query_scalar("SELECT jsonb_agg(to_jsonb(i) ORDER BY warehouse_id,product_id) FROM inventory i").fetch_one(&pool).await.unwrap();
    assert_eq!(after,before);
    assert_eq!(sqlx::query_as::<_,(i64,i64)>("SELECT (SELECT count(*) FROM stock_movements),(SELECT count(*) FROM location_movements)").fetch_one(&pool).await.unwrap(),movements);
    assert_eq!(loc_quantity(&pool,bins[0],id("SP001")).await,40);
    assert_eq!(loc_quantity(&pool,bins[1],id("SP002")).await,65);
    assert_eq!(sqlx::query_scalar::<_,String>("SELECT status FROM stock_transactions WHERE id=$1").bind(d).fetch_one(&pool).await.unwrap(),"PENDING");
}
