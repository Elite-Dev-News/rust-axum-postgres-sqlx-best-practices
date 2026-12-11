use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use bookstore::{AppState, app};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt; // for `oneshot`

// Every #[sqlx::test] gets a brand-new database with our migrations applied.

async fn call(app: Router, method: &str, uri: &str, body: Option<&str>) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(uri);
    if body.is_some() {
        req = req.header("content-type", "application/json");
    }
    let req = req
        .body(body.map(|b| Body::from(b.to_string())).unwrap_or_default())
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[sqlx::test]
async fn lists_seeded_books(pool: PgPool) {
    let (status, body) = call(
        app(AppState { db: pool }),
        "GET",
        "/books?author_id=1",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_array().unwrap().len(), 2);
}

#[sqlx::test]
async fn missing_book_is_404(pool: PgPool) {
    let (status, _) = call(app(AppState { db: pool }), "GET", "/books/999", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn duplicate_book_is_409(pool: PgPool) {
    let body = r#"{"title":"Kindred","author_id":5,"price_cents":1199}"#;
    let (status, json) = call(app(AppState { db: pool }), "POST", "/books", Some(body)).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(json["error"], "that book already exists");
}

#[sqlx::test]
async fn unknown_author_is_400(pool: PgPool) {
    let body = r#"{"title":"Dune","author_id":99,"price_cents":999}"#;
    let (status, _) = call(app(AppState { db: pool }), "POST", "/books", Some(body)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn fifty_buyers_never_oversell(pool: PgPool) {
    // Frankenstein (id 4) has 4 copies.
    let router = app(AppState { db: pool.clone() });
    let mut buyers = tokio::task::JoinSet::new();
    for _ in 0..50 {
        let r = router.clone();
        buyers.spawn(async move { call(r, "POST", "/books/4/buy", None).await.0 });
    }
    let results = buyers.join_all().await;
    let sold = results
        .iter()
        .filter(|s| **s == StatusCode::CREATED)
        .count();
    let sold_out = results
        .iter()
        .filter(|s| **s == StatusCode::CONFLICT)
        .count();
    assert_eq!((sold, sold_out), (4, 46));

    let orders: i64 = sqlx::query_scalar("SELECT count(*) FROM orders WHERE book_id = 4")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(orders, 4);
}
