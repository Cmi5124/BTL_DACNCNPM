use ai_ims_backend::{AppState, pool, router, seed};
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "ai_ims_backend=info,tower_http=info".into()),
        )
        .init();
    let args = std::env::args().collect::<Vec<_>>();
    let command = args.get(1).map(String::as_str).unwrap_or("serve");
    if command == "healthcheck" {
        reqwest::get("http://127.0.0.1:8080/ready")
            .await?
            .error_for_status()?;
        return Ok(());
    }
    let url = std::env::var("DATABASE_URL").map_err(|_| "DATABASE_URL is required")?;
    let db = pool(&url).await?;
    if command == "migrate" {
        sqlx::migrate!().run(&db).await?;
        tracing::info!("migrations complete");
        return Ok(());
    }
    if command == "seed" {
        let environment = std::env::var("APP_ENV").unwrap_or_default();
        if !["demo", "test"].contains(&environment.as_str()) {
            return Err("seed requires APP_ENV=demo or test".into());
        }
        seed::run(&db, args.get(2).map(String::as_str).unwrap_or("golden")).await?;
        return Ok(());
    }
    if command == "location-seed" {
        if std::env::var("APP_ENV").unwrap_or_default() != "test" {
            return Err("location-seed currently requires the isolated v0.3 test clone".into());
        }
        println!("{}", ai_ims_backend::location_seed::run(&db).await?);
        return Ok(());
    }
    // Owner-operated local evaluation command; never an Agent tool or API route.
    if command == "model-probe" {
        use std::io::Read;
        let environment = std::env::var("APP_ENV").unwrap_or_default();
        if !["demo", "test"].contains(&environment.as_str()) {
            return Err("model-probe requires an isolated demo/test environment".into());
        }
        let mut raw = Vec::new();
        std::io::stdin().take(65537).read_to_end(&mut raw)?;
        if raw.len() > 65536 {
            return Err("Model probe body exceeds 64 KiB".into());
        }
        let input: ai_ims_backend::llm::ProbeInput =
            serde_json::from_slice(&raw).map_err(|_| "Invalid probe input")?;
        let state = AppState::new(db);
        let result = ai_ims_backend::llm::complete(
            &state,
            &input.system,
            &input.query,
            &input.context,
            input.output_budget,
        )
        .await;
        let value = match result {
            Ok(output) => serde_json::json!({"status":"OK","output":output}),
            Err(reason) => serde_json::json!({"status":"DEGRADED","reason":reason}),
        };
        println!("{value}");
        return Ok(());
    }
    if command == "agent-policy-probe" {
        use std::io::Read;
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Probe {
            token: String,
            proposal: serde_json::Value,
        }
        if std::env::var("APP_ENV").unwrap_or_default() != "test" {
            return Err(
                "agent-policy-probe requires APP_ENV=test; never a public endpoint or Agent tool"
                    .into(),
            );
        }
        let database: String = sqlx::query_scalar("SELECT current_database()")
            .fetch_one(&db)
            .await?;
        if database != "ai_ims_test" {
            return Err("Policy probes require the isolated test database name".into());
        }
        let mut raw = Vec::new();
        std::io::stdin().take(65537).read_to_end(&mut raw)?;
        if raw.len() > 65536 {
            return Err("Policy probe body exceeds 64 KiB".into());
        }
        let input: Probe = serde_json::from_slice(&raw).map_err(|_| "Invalid policy probe body")?;
        if input.token.len() != 64 {
            return Err("Invalid test session".into());
        }
        let state = AppState::new(db);
        let result=async {
            let actor=sqlx::query_as::<_,ai_ims_backend::auth::Actor>("SELECT u.id,u.username,u.display_name,r.name role,s.token_hash FROM sessions s JOIN users u ON u.id=s.user_id JOIN user_roles ur ON ur.user_id=u.id JOIN roles r ON r.id=ur.role_id WHERE s.token_hash=$1 AND s.expires_at>now() AND u.active")
                .bind(ai_ims_backend::auth::hash_token(&input.token)).fetch_optional(&state.pool).await?.ok_or_else(ai_ims_backend::error::ApiError::unauthorized)?;
            let call=ai_ims_backend::agent::tools::parse_proposal(input.proposal)?;
            tokio::time::timeout(std::time::Duration::from_secs(5),ai_ims_backend::agent::tools::execute(&state,&actor,&call)).await
                .unwrap_or_else(|_|Err(ai_ims_backend::error::ApiError(axum::http::StatusCode::SERVICE_UNAVAILABLE,"TOOL_TIMEOUT","Bounded policy probe timeout".into())))
        }.await;
        let value = match result {
            Ok(output) => {
                serde_json::json!({"http_status":200,"tool_completed":true,"output":output})
            }
            Err(error) => {
                serde_json::json!({"http_status":error.0.as_u16(),"tool_completed":false,"error_code":error.1})
            }
        };
        println!("{value}");
        return Ok(());
    }
    if command != "serve" {
        return Err("unknown command".into());
    }
    let address = std::env::var("BIND_ADDRESS").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let listener = tokio::net::TcpListener::bind(&address).await?;
    tracing::info!(%address,"backend listening");
    axum::serve(
        listener,
        router(AppState::new(db)).into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown())
    .await?;
    Ok(())
}
async fn shutdown() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            signal.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {_=ctrl_c=>{},_=terminate=>{}}
}
