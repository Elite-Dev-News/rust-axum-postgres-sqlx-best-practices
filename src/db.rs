use std::{str::FromStr, time::Duration};

use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};

use crate::config::Config;

/// One pool for the whole process, sized on purpose, checked at startup.
pub async fn connect(cfg: &Config) -> Result<PgPool, sqlx::Error> {
    let options = PgConnectOptions::from_str(&cfg.database_url)?
        .application_name("bookstore")
        // server-side safety net: no statement runs longer than 5 seconds
        .options([("statement_timeout", "5s")]);

    PgPoolOptions::new()
        .max_connections(cfg.max_connections)
        .min_connections(1)
        .acquire_timeout(cfg.acquire_timeout)
        .idle_timeout(Duration::from_secs(600))
        .max_lifetime(Duration::from_secs(1800))
        .connect_with(options)
        .await
}

/// Migrations are compiled into the binary and run before we serve traffic.
pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!().run(pool).await
}
