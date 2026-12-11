//! 50 buyers, 5 copies. Read-then-write versus one atomic UPDATE.
use sqlx::{PgPool, postgres::PgPoolOptions};
use tokio::task::JoinSet;

const KINDRED: i64 = 6;

async fn reset(pool: &PgPool) {
    sqlx::query("DELETE FROM orders WHERE book_id = $1")
        .bind(KINDRED)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("UPDATE books SET stock = 5 WHERE id = $1")
        .bind(KINDRED)
        .execute(pool)
        .await
        .unwrap();
}

// The bug: read the stock in Rust, decide in Rust, write the result back.
async fn buy_naive(pool: PgPool) -> bool {
    let stock: i32 = sqlx::query_scalar("SELECT stock FROM books WHERE id = $1")
        .bind(KINDRED)
        .fetch_one(&pool)
        .await
        .unwrap();
    if stock <= 0 {
        return false;
    }
    sqlx::query("UPDATE books SET stock = $1 WHERE id = $2")
        .bind(stock - 1)
        .bind(KINDRED)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO orders (book_id) VALUES ($1)")
        .bind(KINDRED)
        .execute(&pool)
        .await
        .unwrap();
    true
}

// The fix: let Postgres check and decrement in one statement.
async fn buy_atomic(pool: PgPool) -> bool {
    let mut tx = pool.begin().await.unwrap();
    let left: Option<i32> = sqlx::query_scalar(
        "UPDATE books SET stock = stock - 1 WHERE id = $1 AND stock > 0 RETURNING stock",
    )
    .bind(KINDRED)
    .fetch_optional(&mut *tx)
    .await
    .unwrap();
    if left.is_none() {
        return false; // dropping tx rolls back
    }
    sqlx::query("INSERT INTO orders (book_id) VALUES ($1)")
        .bind(KINDRED)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    true
}

async fn report(pool: &PgPool, label: &str, sold: usize) {
    let (stock, orders): (i32, i64) = sqlx::query_as(
        "SELECT stock, (SELECT count(*) FROM orders WHERE book_id = $1) FROM books WHERE id = $1",
    )
    .bind(KINDRED)
    .fetch_one(pool)
    .await
    .unwrap();
    println!(
        "{label}: 50 buyers, 5 copies -> {sold} told \"you got it\", {orders} orders saved, stock left {stock}"
    );
}

#[tokio::main]
async fn main() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is not set");
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&url)
        .await
        .unwrap();

    for (label, atomic) in [("naive ", false), ("atomic", true)] {
        reset(&pool).await;
        let mut buyers = JoinSet::new();
        for _ in 0..50 {
            let p = pool.clone();
            buyers.spawn(async move {
                if atomic {
                    buy_atomic(p).await
                } else {
                    buy_naive(p).await
                }
            });
        }
        let sold = buyers.join_all().await.into_iter().filter(|ok| *ok).count();
        report(&pool, label, sold).await;
    }
    reset(&pool).await;
}
