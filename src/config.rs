use std::time::Duration;

/// Settings read once at startup. A missing DATABASE_URL stops the app.
pub struct Config {
    pub database_url: String,
    pub max_connections: u32,
    pub bind_addr: String,
    pub acquire_timeout: Duration,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let database_url =
            std::env::var("DATABASE_URL").map_err(|_| "DATABASE_URL is not set".to_string())?;
        let max_connections = match std::env::var("DB_MAX_CONNECTIONS") {
            Ok(v) => v
                .parse()
                .map_err(|_| format!("DB_MAX_CONNECTIONS is not a number: {v}"))?,
            Err(_) => 10,
        };
        let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
        Ok(Self {
            database_url,
            max_connections,
            bind_addr,
            acquire_timeout: Duration::from_secs(3),
        })
    }
}
