use std::net::SocketAddr;

use traveler_core::plans;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    dotenvy::dotenv().ok();
    let env = |key: &str, default: &str| std::env::var(key).unwrap_or_else(|_| default.into());
    let database_url = env(
        "DATABASE_URL",
        "postgres://traveler:traveler@127.0.0.1:5432/traveler",
    );
    let redis_url = env("REDIS_URL", "redis://127.0.0.1:6379");
    let bind: SocketAddr = env("API_BIND", "127.0.0.1:8091").parse()?;
    let web_dir = std::env::var_os("WEB_DIR").map(Into::into);

    let pool = plans::connect(&database_url).await?;
    let app = traveler_api::router(pool, &redis_url, web_dir).await;
    let listener = tokio::net::TcpListener::bind(bind).await?;
    tracing::info!(%bind, "traveler-api on /api");
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
