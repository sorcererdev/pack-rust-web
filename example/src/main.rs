//! Starts the server: reads the settings, opens and migrates the database, serves the app.

use std::sync::Arc;

use anyhow::Context;
use tracing_subscriber::EnvFilter;

use tracker::app;
use tracker::shared::clock::SystemClock;
use tracker::shared::config::Config;
use tracker::shared::{db, sessions};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let config = Config::from_env();
    let pool = db::connect(&config.database_url)
        .await
        .with_context(|| format!("opening the database at {}", config.database_url))?;
    let sessions = sessions::layer(pool.clone(), config.secure_cookies)
        .await
        .context("setting up the session store")?;
    let router = app::build(app::state(&pool, Arc::new(SystemClock)), sessions);

    let listener = tokio::net::TcpListener::bind(&config.bind)
        .await
        .with_context(|| format!("listening on {}", config.bind))?;
    tracing::info!("serving on http://{}", config.bind);
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("serving")
}

/// Ctrl-C ends the server after the requests in flight are answered.
async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}
