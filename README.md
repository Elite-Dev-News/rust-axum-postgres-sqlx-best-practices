# Rust Axum Postgres with SQLx: production best practices

The full code from the Elite Dev News video **Rust Axum Postgres with SQLx: Production Best Practices**.

Video: https://youtu.be/op7CrrNVRdU

Part 3 of the **Best Practices & Integrations** series. The bookstore REST API was first built on SQLite in our
[Rust Axum Full Course](https://youtu.be/AP9YlpMXKcg). This version moves it to PostgreSQL 18 the way you would set it up
for production: one tuned [SQLx](https://github.com/launchbadge/sqlx) pool that fails fast at startup, migrations embedded
in the binary, SQL checked at compile time (with offline mode for CI), database errors turned into clean 404 / 409 / 400
answers, a server-side statement timeout, a "buy a book" endpoint that can't oversell, integration tests that get a fresh
database each, and a shutdown that closes the pool last.

Tested with **Rust 1.100**, **PostgreSQL 18** (postgres:18-alpine), axum 0.8.9, sqlx 0.9.1, sqlx-cli 0.9.1, tokio 1.54 and tower-http 0.7.1.

## Run it

```bash
git clone https://github.com/Elite-Dev-News/rust-axum-postgres-sqlx-best-practices
cd rust-axum-postgres-sqlx-best-practices
docker compose up -d --wait            # PostgreSQL 18 on 127.0.0.1:5432 (set PG_PORT to change it)
cp .env.example .env && set -a && . ./.env && set +a
cargo run                              # runs the embedded migrations, then serves on 127.0.0.1:8080
```

```bash
curl -s "localhost:8080/books?author_id=1"
curl -s localhost:8080/books --json '{"title":"Parable of the Sower","author_id":5,"price_cents":1099,"stock":2}'
curl -s -X POST localhost:8080/books/1/buy      # {"order_id":1,"book_id":1,"stock_left":11}
curl -s localhost:8080/readyz                   # ready
```

Tests (each `#[sqlx::test]` creates its own database on the server in `DATABASE_URL`, so the user needs permission to create databases):

```bash
cargo test
```

The `query!` macros check SQL against the database at build time. Without a database, builds use the committed
`.sqlx/` query data (`SQLX_OFFLINE=true cargo build`). After changing a query, refresh it:

```bash
cargo install sqlx-cli --version 0.9.1 --no-default-features --features postgres,rustls
cargo sqlx prepare        # needs DATABASE_URL; commit the .sqlx/ folder
```

## Chapters → code

| Chapter in the video | Code |
| --- | --- |
| PostgreSQL 18 with Docker Compose and a healthcheck | [compose.yaml](compose.yaml), [.env.example](.env.example) |
| SQLx connection pool: PgPoolOptions and fail-fast startup | [src/db.rs](src/db.rs), [src/config.rs](src/config.rs), [src/main.rs](src/main.rs) |
| Embedded migrations with sqlx migrate | [migrations/](migrations), `migrate` in [src/db.rs](src/db.rs) |
| Compile-time checked queries with the query macro | [src/books.rs](src/books.rs) |
| Offline mode: cargo sqlx prepare for CI | [.sqlx/](.sqlx) |
| Mapping RowNotFound to 404 and 23505 to 409 | [src/error.rs](src/error.rs); demo: [examples/db_errors.rs](examples/db_errors.rs) |
| Query timeouts: what really stops a slow query | `statement_timeout` in [src/db.rs](src/db.rs); demo: [examples/timeout.rs](examples/timeout.rs) |
| The overselling race: 50 buyers, 5 books | demo (wrong on purpose, then fixed): [examples/oversell.rs](examples/oversell.rs) |
| Atomic UPDATE RETURNING and a transaction | `buy_book` in [src/books.rs](src/books.rs) |
| Integration tests with sqlx test | [tests/api.rs](tests/api.rs) |
| Closing the pool on graceful shutdown | [src/main.rs](src/main.rs) |

The demos run with `cargo run --example oversell` (also `timeout`, `db_errors`) and need `DATABASE_URL`.
`oversell` resets the stock of book 6 before and after it runs.

## Layout

```
compose.yaml        local PostgreSQL 18 with a pg_isready healthcheck
migrations/         SQL migrations, embedded into the binary by sqlx::migrate!()
.sqlx/              prepared query data for offline builds (cargo sqlx prepare)
src/config.rs       settings from environment variables, checked once at startup
src/db.rs           the pool (sizes, timeouts, statement_timeout) and migrations
src/books.rs        handlers with compile-time checked queries; buy_book is the transaction
src/error.rs        sqlx errors mapped to HTTP answers
src/lib.rs          the router, health and readiness checks
src/main.rs         startup order and graceful shutdown (server first, pool last)
tests/api.rs        #[sqlx::test] integration tests through the real router
examples/           the demos from the video
```

## Series

Part of the **Best Practices & Integrations** series on [Elite Dev News](https://www.youtube.com/@elitedev-news).
More code: [github.com/Elite-Dev-News](https://github.com/Elite-Dev-News).

## Licence

MIT. Elite Dev News is not affiliated with the PostgreSQL, SQLx, Axum or Tokio projects or the Rust Foundation.
