use bookstore::{AppState, app, config::Config, db};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| "bookstore=info".into()),
        )
        .without_time()
        .init();

    // Fail fast: bad config or an unreachable database stops us before we serve.
    let cfg = Config::from_env()?;
    let pool = db::connect(&cfg).await?;
    tracing::info!(max_connections = cfg.max_connections, "database connected");
    db::migrate(&pool).await?;
    tracing::info!("migrations up to date");

    let listener = tokio::net::TcpListener::bind(&cfg.bind_addr).await?;
    tracing::info!("listening on http://{}", listener.local_addr()?);
    axum::serve(listener, app(AppState { db: pool.clone() }))
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    tracing::info!("http server stopped");

    // Close the pool last, after in-flight requests have finished.
    pool.close().await;
    tracing::info!("pool closed");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = tokio::signal::ctrl_c();
    let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .expect("failed to listen for SIGTERM");
    tokio::select! {
        _ = ctrl_c => {},
        _ = term.recv() => {},
    }
    tracing::info!("shutting down");
}
