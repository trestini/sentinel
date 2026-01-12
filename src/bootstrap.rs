use std::{env::var, str::FromStr, time::Duration};

use sqlx::ConnectOptions;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tracing::{info, instrument, log::LevelFilter};

use anyhow::Context;

use crate::state::AppState;

#[instrument(
    name = "bootstrap",
    fields(request_id = %"TODO_UUID")
)]
pub async fn start() -> anyhow::Result<AppState> {
    let db_url = var("DATABASE_URL").expect("DATABASE URL must be set");

    let db_opts = PgConnectOptions::from_str(&db_url)
        .context("Failed to set pg connection options")?
        .log_statements(LevelFilter::Info)
        .log_slow_statements(LevelFilter::Warn, Duration::from_secs(1));

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(3))
        .connect_with(db_opts)
        .await
        .context("Failed to connect with database")?;

    info!("Database Connection configured");

    Ok(AppState::new(pool))
}
