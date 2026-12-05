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
