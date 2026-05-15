# Axum Monolithic Boilerplate

A production-ready **Axum + Rust modular monolith** boilerplate.

It is one deployable HTTP API, organized by feature modules so the codebase can grow without turning into a tangled single-file app.

## Stack

- Rust 1.95+
- Rust 2024 edition
- Axum 0.8
- Tokio
- Tower HTTP middleware
- Serde JSON
- Tracing
- In-memory repository example
- Integration tests with `tower::ServiceExt`
- Docker and Docker Compose

## Project structure

```txt
axum-monolithic-boilerplate/
├─ src/
│  ├─ main.rs
│  ├─ lib.rs
│  ├─ app.rs
│  ├─ config.rs
│  ├─ state.rs
│  ├─ common/
│  │  ├─ error.rs
│  │  ├─ request_id.rs
│  │  └─ response.rs
│  ├─ middleware/
│  │  ├─ request_id.rs
│  │  └─ security_headers.rs
│  └─ modules/
│     ├─ health/
│     ├─ root/
│     └─ users/
│        ├─ dto.rs
│        ├─ handlers.rs
│        ├─ model.rs
│        ├─ repository.rs
│        └─ service.rs
├─ tests/
│  └─ api_test.rs
├─ http/
│  └─ requests.http
├─ Cargo.toml
├─ Dockerfile
├─ docker-compose.yml
├─ Makefile
└─ AGENTS.md
```

## Run locally

```bash
cp .env.example .env
cargo run
```

Open:

```txt
http://localhost:8080
http://localhost:8080/health
http://localhost:8080/api/v1/users
```

## Test

```bash
cargo test
```

## Full check

```bash
make check
```

This runs formatting, Clippy, and tests.

## Build

```bash
cargo build --release
./target/release/axum-rust-monolithic-boilerplate
```

## Docker

```bash
cp .env.example .env
docker compose up --build
```

## API routes

```txt
GET    /                         Root metadata
GET    /health                   Health check
GET    /api/v1/health            API health check
GET    /api/v1/users             List users
POST   /api/v1/users             Create user
GET    /api/v1/users/{id}        Get user by ID
PATCH  /api/v1/users/{id}        Update user
DELETE /api/v1/users/{id}        Delete user
```

## Example request

```bash
curl -X POST http://localhost:8080/api/v1/users \
  -H "content-type: application/json" \
  -d '{"name":"Ada Lovelace","email":"ada@example.com"}'
```

## Response format

Success:

```json
{
  "ok": true,
  "data": {},
  "requestId": "..."
}
```

Error:

```json
{
  "ok": false,
  "error": {
    "code": "NOT_FOUND",
    "message": "The requested endpoint was not found."
  },
  "requestId": "..."
}
```

Every response also includes an `x-request-id` header.

## Architecture

This project uses a modular monolith pattern:

```txt
router → handler → service → repository
```

Example users module:

```txt
users/handlers.rs     HTTP layer
users/service.rs      business logic
users/repository.rs   persistence boundary
users/dto.rs          request and response DTOs
users/model.rs        domain model
```

The repository is in-memory so the app runs immediately. Replace it with SQLx, SeaORM, Diesel, SurrealDB, MongoDB, Redis, or your preferred persistence layer when needed.

## Environment variables

```txt
APP_ENV=local
APP_HOST=0.0.0.0
APP_PORT=8080
CORS_ORIGIN=*
REQUEST_BODY_LIMIT_BYTES=1048576
RUST_LOG=axum_monolithic_boilerplate=debug,tower_http=debug
```

Do not commit `.env` files or secrets.

## Suggested next additions

- SQLx/PostgreSQL repository implementation
- Database migrations
- Authentication middleware
- Rate limiting
- OpenAPI generation with `utoipa`
- CI workflow
- Production observability exporter
