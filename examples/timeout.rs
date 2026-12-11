//! Does a timed-out sqlx query really stop on the server?
use std::time::{Duration, Instant};

use bookstore::{config::Config, db};

async fn still_running(pool: &sqlx::PgPool) -> Vec<(i32, String)> {
    sqlx::query_as(
        "SELECT pid, state FROM pg_stat_activity
         WHERE query = 'SELECT pg_sleep(10)' AND pid <> pg_backend_pid()",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

#[tokio::main]
async fn main() {
    let cfg = Config::from_env().unwrap();
    let pool = db::connect(&cfg).await.unwrap(); // has statement_timeout = 5s

    // 1. Client-side: give up after 2 seconds.
    let start = Instant::now();
    let res = tokio::time::timeout(
        Duration::from_secs(2),
        sqlx::query("SELECT pg_sleep(10)").execute(&pool),
    )
    .await;
    println!(
        "tokio timeout: {:?} after {:.3?}",
        res.map(|_| ()),
        start.elapsed()
    );
    for _ in 0..4 {
        println!(
            "t={:.1?} still running on the server: {:?}",
            start.elapsed(),
            still_running(&pool).await
        );
        tokio::time::sleep(Duration::from_secs(1)).await;
    }

    // 2. Server-side: statement_timeout stops it.
    let start = Instant::now();
    let err = sqlx::query("SELECT pg_sleep(10)")
        .execute(&pool)
        .await
        .unwrap_err();
    let code = err
        .as_database_error()
        .and_then(|d| d.code())
        .unwrap_or_default();
    println!(
        "statement_timeout after {:.3?}: code {code}: {err}",
        start.elapsed()
    );
}
