use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};

use crate::{error::AppError, state::AppState};

#[derive(Serialize)]
pub struct Book {
    pub id: i64,
    pub title: String,
    pub author_id: i64,
    pub year: Option<i32>,
    pub price_cents: i64,
    pub stock: i32,
}

#[derive(Deserialize)]
pub struct ListParams {
    pub author_id: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Deserialize)]
pub struct NewBook {
    pub title: String,
    pub author_id: i64,
    pub year: Option<i32>,
    pub price_cents: i64,
    #[serde(default)]
    pub stock: i32,
}

#[derive(Serialize)]
pub struct Order {
    pub order_id: i64,
    pub book_id: i64,
    pub stock_left: i32,
}

pub async fn list_books(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> Result<Json<Vec<Book>>, AppError> {
    let limit = params.limit.unwrap_or(20).clamp(1, 100);
    let books = sqlx::query_as!(
        Book,
        "SELECT id, title, author_id, year, price_cents, stock
         FROM books
         WHERE ($1::bigint IS NULL OR author_id = $1)
         ORDER BY id LIMIT $2",
        params.author_id,
        limit
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(books))
}

pub async fn get_book(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Book>, AppError> {
    let book = sqlx::query_as!(
        Book,
        "SELECT id, title, author_id, year, price_cents, stock
         FROM books WHERE id = $1",
        id
    )
    .fetch_one(&state.db)
    .await?; // RowNotFound becomes 404
    Ok(Json(book))
}

pub async fn create_book(
    State(state): State<AppState>,
    Json(new): Json<NewBook>,
) -> Result<(StatusCode, Json<Book>), AppError> {
    if new.title.trim().is_empty() {
        return Err(AppError::BadRequest("title is required".into()));
    }
    let book = sqlx::query_as!(
        Book,
        "INSERT INTO books (title, author_id, year, price_cents, stock)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id, title, author_id, year, price_cents, stock",
        new.title.trim(),
        new.author_id,
        new.year,
        new.price_cents,
        new.stock
    )
    .fetch_one(&state.db)
    .await?; // 23505 becomes 409, 23503 becomes 400
    Ok((StatusCode::CREATED, Json(book)))
}

/// Buy one copy: take it from stock and record the order, both or neither.
pub async fn buy_book(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<(StatusCode, Json<Order>), AppError> {
    let mut tx = state.db.begin().await?;

    // One atomic statement: Postgres checks and decrements under a row lock.
    let stock_left = sqlx::query_scalar!(
        "UPDATE books SET stock = stock - 1
         WHERE id = $1 AND stock > 0
         RETURNING stock",
        id
    )
    .fetch_optional(&mut *tx)
    .await?;

    let Some(stock_left) = stock_left else {
        // nothing updated: either no such book, or it is sold out
        let exists = sqlx::query_scalar!("SELECT EXISTS (SELECT 1 FROM books WHERE id = $1)", id)
            .fetch_one(&mut *tx)
            .await?;
        return Err(if exists == Some(true) {
            AppError::Conflict("sold out".into())
        } else {
            AppError::NotFound
        });
    };

    let order_id = sqlx::query_scalar!("INSERT INTO orders (book_id) VALUES ($1) RETURNING id", id)
        .fetch_one(&mut *tx)
        .await?;

    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(Order {
            order_id,
            book_id: id,
            stock_left,
        }),
    ))
}
