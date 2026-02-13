use anyhow::Context;
use ems::{api::auth::AppState, app_router, config::AppConfig};
use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_target(false)
        .compact()
        .init();

    let config = AppConfig::from_env().context("failed to load application config")?;
    let bind_addr = config.bind_addr.clone();

    let state = AppState {
        jwt_secret: config.jwt_secret,
    };
    let app = app_router(state);

    let listener = TcpListener::bind(&bind_addr)
        .await
        .with_context(|| format!("failed to bind {}", bind_addr))?;
    info!(%bind_addr, "ems backend listening");

    axum::serve(listener, app)
        .await
        .context("axum server exited with error")?;
    Ok(())
}
