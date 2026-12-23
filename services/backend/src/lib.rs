pub mod ai;
pub mod agent;
pub mod analytics;
pub mod auth;
pub mod error;
pub mod master;
pub mod knowledge;
pub mod knowledge_graph;
pub mod location_seed;
pub mod locations;
pub mod location_ops;
pub mod llm;
pub mod seed;
pub mod simulation;
pub mod transactions;
pub mod users;
pub mod web_auth;

use axum::{
    Json, Router,
    extract::DefaultBodyLimit,
    http::{HeaderValue, Method},
    routing::{get, post, put},
};
use serde_json::json;
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::{
    collections::HashMap,
    net::IpAddr,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tower_http::{
    cors::CorsLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::TraceLayer,
};
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub web_auth: Option<Arc<web_auth::WebAuth>>,
    pub pool: PgPool,
    pub ai_client: reqwest::Client,
    pub ai_url: String,
    pub ai_slots: Arc<tokio::sync::Semaphore>,
    pub agent_llm_enabled: bool,
    pub(crate) conversations: Arc<agent::conversation::Memory>,
    pub login_attempts: Arc<Mutex<HashMap<IpAddr, (Instant, u32)>>>,
    pub dummy_password: String,
}
impl AppState {
    pub fn new(pool: PgPool) -> Self {
        Self {
            web_auth: web_auth::WebAuth::load(&pool).map(Arc::new),
            pool,
            ai_client: reqwest::Client::builder()
                .timeout(Duration::from_secs(25))
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .expect("HTTP client configuration"),
            ai_url: std::env::var("AI_URL").unwrap_or_else(|_| "http://ai:8081".into()),
            ai_slots: Arc::new(tokio::sync::Semaphore::new(1)),
            agent_llm_enabled: std::env::var("AGENT_LLM_ENABLED").is_ok_and(|value| value == "true"),
            conversations: Arc::default(),
            login_attempts: Arc::new(Mutex::new(HashMap::new())),
            dummy_password: auth::hash_password(&Uuid::new_v4().to_string())
                .expect("Argon2 configuration"),
        }
    }
}
pub async fn pool(url: &str) -> std::result::Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(12)
        .acquire_timeout(Duration::from_secs(3))
        .after_connect(|connection, _| {
            Box::pin(async move {
                sqlx::query("SET statement_timeout='10s'")
                    .execute(&mut *connection)
                    .await?;
                // Measured historical query: JIT compilation alone took 3.8 s.
                // Scope this setting to application connections; keep SQL and
                // exact NUMERIC calculations identical.
                sqlx::query("SET jit=off")
                    .execute(&mut *connection)
                    .await?;
                Ok(())
            })
        })
        .connect(url)
        .await
}
pub fn router(state: AppState) -> Router {
    let origins = if state.web_auth.is_some() {
        vec!["http://127.0.0.1:5174"]
    } else { vec![
        "http://localhost:5173",
        "http://127.0.0.1:5173",
        "http://tauri.localhost",
        "https://tauri.localhost",
        "tauri://localhost",
    ] }
    .into_iter()
    .map(|s| s.parse::<HeaderValue>().expect("constant origin"))
    .collect::<Vec<_>>();
    let api = Router::new()
        .route("/auth/login", post(auth::login))
        .route("/auth/options", get(web_auth::options))
        .route("/auth/gmail", post(web_auth::gmail_login))
        .route("/auth/password", post(web_auth::set_password))
        .route("/auth/google/start", post(web_auth::google_start))
        .route("/auth/google/finish", post(web_auth::google_finish))
        .route("/auth/me", get(auth::me).put(users::update_me))
        .route("/auth/logout", post(auth::logout))
        .route("/users", get(users::list).post(users::create))
        .route("/users/{id}", put(users::update))
        .route("/roles", get(users::roles))
        .route("/inventory", get(analytics::inventory))
        .route(
            "/inventory/{warehouse}/{product}/thresholds",
            put(master::thresholds),
        )
        .route(
            "/transactions",
            get(transactions::list).post(transactions::create),
        )
        .route(
            "/transactions/{id}",
            get(transactions::detail).put(transactions::edit),
        )
        .route(
            "/transactions/{id}/{action}",
            post(transactions::transition),
        )
        .route("/analytics", get(analytics::dashboard))
        .route("/reports", get(analytics::reports))
        .route("/audit", get(analytics::audit))
        .route("/ai/query", post(ai::query))
        .route("/agent/query", post(agent::query))
        .route("/agent/confirm", post(agent::confirm_action))
        .route("/storage/layout", get(locations::layout).post(locations::create_layout))
        .route("/storage/layout/{kind}/{id}", put(locations::update_parent))
        .route("/storage/profiles/{id}", get(locations::profile).put(locations::save_profile))
        .route("/storage/locations", get(locations::list))
        .route("/storage/locations/{id}", get(locations::detail).put(locations::update))
        .route("/storage/recommendations", get(locations::recommendations))
        .route("/storage/utilization", get(locations::utilization))
        .route("/storage/warehouse-utilization", get(locations::warehouse_utilization))
        .route("/storage/optimization", get(locations::optimization))
        .route("/storage/priorities", get(simulation::priorities))
        .route("/storage/simulate", post(simulation::run))
        .route("/storage/movements", get(locations::movements))
        .route("/transactions/{id}/allocations", get(location_ops::allocations).put(location_ops::save_allocations))
        .route("/storage/transfers", get(location_ops::transfers).post(location_ops::create_transfer))
        .route("/storage/transfers/{id}", put(location_ops::edit_transfer))
        .route("/storage/transfers/{id}/{action}", post(location_ops::transition_transfer))
        .route("/storage/stocktakes", get(location_ops::stocktakes).post(location_ops::create_stocktake))
        .route("/storage/stocktakes/snapshot", post(location_ops::start_stocktake))
        .route("/storage/stocktakes/{id}/counts", put(location_ops::save_counts))
        .route("/storage/stocktakes/{id}/{action}", post(location_ops::transition_stocktake))
        .route("/{resource}", get(master::list).post(master::create))
        .route(
            "/{resource}/{id}",
            put(master::update).delete(master::deactivate),
        );
    Router::new().route("/health",get(||async{Json(json!({"status":"ok","version":env!("CARGO_PKG_VERSION")}))}))
        .route("/ready",get(|axum::extract::State(s):axum::extract::State<AppState>|async move {
            sqlx::query("SELECT 1").execute(&s.pool).await.map(|_|Json(json!({"status":"ready"}))).map_err(error::ApiError::from)
        }))
        .route("/openapi.json",get(||async{( [(axum::http::header::CONTENT_TYPE,"application/json")],include_str!("../../../docs/architecture/openapi.json"))}))
        .nest("/api/v1",api).with_state(state)
        .layer(DefaultBodyLimit::max(65536))
        .layer(CorsLayer::new().allow_origin(origins).allow_methods([Method::GET,Method::POST,Method::PUT,Method::DELETE]).allow_headers([axum::http::header::AUTHORIZATION,axum::http::header::CONTENT_TYPE]))
        .layer(tower_http::timeout::TimeoutLayer::new(Duration::from_secs(35)))
        .layer(axum::middleware::map_response(|response:axum::response::Response| async move {
            if response.status().is_client_error() && !response.headers().get(axum::http::header::CONTENT_TYPE).is_some_and(|v|v.as_bytes().starts_with(b"application/json")) {
                let (mut parts,_)=response.into_parts();
                parts.headers.insert(axum::http::header::CONTENT_TYPE,HeaderValue::from_static("application/json"));
                axum::response::Response::from_parts(parts,axum::body::Body::from(json!({"error":{"code":"INVALID_REQUEST","message":"Yêu cầu, dữ liệu hoặc thời gian chờ không hợp lệ"}}).to_string()))
            } else {response}
        }))
        .layer(TraceLayer::new_for_http()).layer(PropagateRequestIdLayer::x_request_id()).layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
}
