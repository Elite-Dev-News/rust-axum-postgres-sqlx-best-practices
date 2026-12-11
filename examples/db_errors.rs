//! What sqlx gives you when Postgres says no.
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is not set");
    let pool = PgPoolOptions::new().connect(&url).await.unwrap();

    let err =
        sqlx::query("INSERT INTO books (title, author_id, price_cents) VALUES ('Kindred', 5, 999)")
            .execute(&pool)
            .await
            .unwrap_err();
    let db = err.as_database_error().unwrap();
    println!(
        "duplicate:  code {:?}, constraint {:?}, unique? {}",
        db.code(),
        db.constraint(),
        db.is_unique_violation()
    );
    println!("            message: {}", db.message());

    let err =
        sqlx::query("INSERT INTO books (title, author_id, price_cents) VALUES ('Dune', 99, 999)")
            .execute(&pool)
            .await
            .unwrap_err();
    let db = err.as_database_error().unwrap();
    println!(
        "bad author: code {:?}, constraint {:?}, foreign key? {}",
        db.code(),
        db.constraint(),
        db.is_foreign_key_violation()
    );

    let err = sqlx::query("SELECT id FROM books WHERE id = 999")
        .fetch_one(&pool)
        .await
        .unwrap_err();
    println!("no row:     {err:?}");
}
