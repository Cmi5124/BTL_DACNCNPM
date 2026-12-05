use super::*;
use ai_ims_backend::{ai, auth};
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Instant,
};

async fn actor(pool: &PgPool, token: &str) -> auth::Actor {
    sqlx::query_as("SELECT u.id,u.username,u.display_name,r.name role,s.token_hash FROM sessions s JOIN users u ON u.id=s.user_id JOIN user_roles ur ON ur.user_id=u.id JOIN roles r ON r.id=ur.role_id WHERE s.token_hash=$1")
        .bind(auth::hash_token(token)).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn llm_invalid_raw_selection_is_separate_from_correct_final_fallback(pool: PgPool) {
    let (url, client) = setup(&pool).await;
    let session = token(&client, &url, "admin").await;
    let original = actor(&pool, &session).await;
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = calls.clone();
    let mock=axum::Router::new().route("/v1/chat/completions",axum::routing::post(move ||{let counted=counted.clone();async move {
        counted.fetch_add(1,Ordering::SeqCst);
        axum::Json(json!({"choices":[{"message":{"content":"{\"intent\":\"INVENTORY_VALUE\",\"metric_ids\":[\"INVENTED_METRIC\"],\"record_ids\":[]}"}}]}))
    }}));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, mock).await.unwrap() });
    let mut state = AppState::new(pool.clone());
    state.ai_url = format!("http://{address}");
    let input: ai::Input = serde_json::from_value(json!({"query":"Giá trị tồn kho"})).unwrap();
    let result = ai::query(axum::extract::State(state), original, axum::Json(input))
        .await
        .unwrap()
        .0;
    assert_eq!(calls.load(Ordering::SeqCst), 1); // Mock transport, not a real-model inference.
    assert_eq!(result["model_status"], "degraded");
    assert_eq!(result["fallback_reason"], "invalid_model_selection");
    assert_eq!(result["validation"], "FALLBACK");
    let exact: String =
        sqlx::query_scalar("SELECT round(sum(quantity*average_cost))::text FROM inventory")
            .fetch_one(&pool)
            .await
            .unwrap();
    let rendered_digits = result["answer"]
        .as_str()
        .unwrap()
        .chars()
        .filter(char::is_ascii_digit)
        .collect::<String>();
    assert_eq!(rendered_digits, exact);
    let raw_correct: bool = sqlx::query_scalar(
        "SELECT (metadata->>'raw_correct')::boolean FROM ai_messages WHERE role='assistant'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(!raw_correct); // LM28/37/38: raw FAIL remains FAIL even when final facts are correct.
}

#[sqlx::test(migrations = "./migrations")]
async fn llm_actual_twenty_second_timeout_and_resource_bounds(pool: PgPool) {
    let (url, client) = setup(&pool).await;
    let session = token(&client, &url, "admin").await;
    let mock = axum::Router::new().route(
        "/props",
        axum::routing::get(|| async {
            tokio::time::sleep(std::time::Duration::from_secs(25)).await;
            axum::Json(json!({"total_slots":1,"default_generation_settings":{"n_ctx":4096}}))
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, mock).await.unwrap() });
    let mut state = AppState::new(pool);
    state.ai_url = format!("http://{address}");
    for budget in [0, 385] {
        assert_eq!(
            ai_ims_backend::llm::complete(&state, "JSON", "test", &json!(null), budget)
                .await
                .unwrap_err(),
            "MODEL_INPUT_INVALID"
        );
    }
    assert_eq!(
        ai_ims_backend::llm::complete(&state, "JSON", &"x".repeat(1001), &json!(null), 32)
            .await
            .unwrap_err(),
        "MODEL_INPUT_INVALID"
    );
    let cloned = state.clone();
    let began = Instant::now();
    let pending = tokio::spawn(async move {
        ai_ims_backend::llm::complete(&cloned, "JSON", "test", &json!(null), 32).await
    });
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    assert_eq!(
        client
            .get(format!("{url}/products"))
            .bearer_auth(&session)
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    assert_eq!(pending.await.unwrap().unwrap_err(), "MODEL_TIMEOUT");
    assert!((19.0..23.0).contains(&began.elapsed().as_secs_f64()));
    assert_eq!(state.ai_slots.available_permits(), 1); // Timed-out future released the sole permit.
}
