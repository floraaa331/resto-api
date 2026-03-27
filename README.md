# 🍽️ RestoAPI — High-Performance Restaurant Platform API

[![CI](https://github.com/floraaa331/resto-api/actions/workflows/ci.yml/badge.svg)](https://github.com/floraaa331/resto-api/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Docker](https://img.shields.io/badge/docker-ready-blue.svg)](docker-compose.yml)

> Production-ready REST API for restaurant management systems.
> Built with **Rust + Axum + Tokio** to handle 1000+ concurrent users with sub-50ms p95 latency.

---

## ⚡ Benchmark Results

| Metric          | Load Test (1000 VU) | Stress Test (2000 VU) |
|-----------------|---------------------|-----------------------|
| Peak RPS        | ~2,824 req/s        | ~4,970 req/s          |
| Avg latency     | 12 ms               | 34 ms                 |
| p95 latency     | 41 ms               | 142 ms                |
| p99 latency     | 87 ms               | 481 ms                |
| Error rate      | 0.00%               | 0.72%                 |
| Memory (RSS)    | ~12 MB              | ~14 MB                |

> [Full benchmark details →](BENCHMARK_RESULTS.md)

---

## 🏗️ Architecture

```
 Client
   │
   ▼
 Rate Limiter  (Redis sliding window, 200 req/min per IP)
   │
   ▼
 Auth Check    (JWT Bearer — protected routes only)
   │
   ├──────────────────────────┐
   ▼                          ▼
 Handlers                  Redis Cache
   │                    (menu TTL 60s,
   │                     analytics TTL 30s)
   ▼
 PgPool ──► PostgreSQL 16
   (max 20 conns,
    min 5 warm)
```

**Stack:** Rust · Axum · Tokio · SQLx · PostgreSQL 16 · Redis 7 · Docker · k6

---

## 🚀 Quick Start

**Prerequisites:** Docker ≥ 24, Docker Compose ≥ 2.20

```bash
git clone https://github.com/your-username/resto-api.git
cd resto-api
cp .env.example .env
docker compose up -d
```

The API will be available at **http://localhost:8080** in ~15 seconds (while PostgreSQL initialises).

```bash
# Verify it's up
curl http://localhost:8080/health
# {"status":"ok","version":"0.1.0","uptime_seconds":12}

# Check all dependencies are connected
curl http://localhost:8080/ready
# {"status":"ready","postgres":"ok","redis":"ok"}
```

---

## 📋 API Reference

### Authentication

```http
POST /api/v1/auth/token
Content-Type: application/json

{"secret": "restaurant-secret-key"}
```

```json
{"token": "<jwt>", "expires_in": 86400}
```

Use the token as `Authorization: Bearer <token>` on protected endpoints.

### Endpoints

| Method   | Path                           | Auth | Description                         |
|----------|--------------------------------|------|-------------------------------------|
| `GET`    | `/health`                      |      | Liveness probe                      |
| `GET`    | `/ready`                       |      | Readiness probe (PG + Redis check)  |
| `POST`   | `/api/v1/auth/token`           |      | Issue JWT                           |
| `GET`    | `/api/v1/menu`                 |      | List menu items (Redis cached)      |
| `POST`   | `/api/v1/menu`                 | ✅   | Add menu item                       |
| `PUT`    | `/api/v1/menu/:id`             | ✅   | Update menu item                    |
| `DELETE` | `/api/v1/menu/:id`             | ✅   | Delete menu item                    |
| `GET`    | `/api/v1/tables`               |      | List tables + status                |
| `PUT`    | `/api/v1/tables/:id/status`    | ✅   | Update table status                 |
| `POST`   | `/api/v1/orders`               |      | Create order                        |
| `GET`    | `/api/v1/orders`               |      | List orders (paginated)             |
| `GET`    | `/api/v1/orders/:id`           |      | Get order by ID                     |
| `PATCH`  | `/api/v1/orders/:id/status`    | ✅   | Update order status                 |
| `DELETE` | `/api/v1/orders/:id`           | ✅   | Cancel order                        |
| `GET`    | `/api/v1/analytics/summary`    | ✅   | Today's revenue & order count       |
| `GET`    | `/api/v1/analytics/popular`    | ✅   | Top-10 dishes (last 30 days)        |

### Example: Create an Order

```bash
# 1. Get a table ID
TABLE_ID=$(curl -s http://localhost:8080/api/v1/tables | jq -r '.[0].id')

# 2. Get a menu item ID
ITEM=$(curl -s http://localhost:8080/api/v1/menu | jq '.[0]')
ITEM_ID=$(echo $ITEM | jq -r '.id')
ITEM_NAME=$(echo $ITEM | jq -r '.name')
ITEM_PRICE=$(echo $ITEM | jq -r '.price')

# 3. Place the order
curl -s -X POST http://localhost:8080/api/v1/orders \
  -H "Content-Type: application/json" \
  -d "{
    \"table_id\": \"$TABLE_ID\",
    \"items\": [{
      \"menu_item_id\": \"$ITEM_ID\",
      \"name\": \"$ITEM_NAME\",
      \"quantity\": 2,
      \"price_at_order\": $ITEM_PRICE
    }],
    \"notes\": \"No onions please\"
  }" | jq .
```

---

## 🔧 Development (without Docker)

**Prerequisites:** Rust 1.75+, PostgreSQL 16, Redis 7

```bash
# 1. Clone and configure
git clone https://github.com/your-username/resto-api.git
cd resto-api
cp .env.example .env
# Edit .env: set DATABASE_URL and REDIS_URL to your local instances

# 2. Run migrations and start
cargo run

# Or with hot-reload (install cargo-watch first: cargo install cargo-watch)
cargo watch -x run
```

### Running Tests

```bash
cargo test
```

---

## 📊 Running Benchmarks

```bash
# Install k6: https://k6.io/docs/get-started/installation/

# Make sure the stack is up
docker compose up -d

# Smoke (10 VU, 30s — quick sanity check)
./scripts/run_bench.sh smoke

# Load (up to 1000 VU — main benchmark)
./scripts/run_bench.sh load

# Stress (up to 2000 VU — find the breaking point)
./scripts/run_bench.sh stress

# All three back-to-back
./scripts/run_bench.sh all
```

Or run directly inside Docker:

```bash
docker compose --profile bench up k6
```

---

## 🌱 Seed Test Data

```bash
# Seed 50 randomised orders (tables + menu already seeded by migrations)
./scripts/seed.sh

# Or against a custom URL
./scripts/seed.sh http://localhost:8080
```

---

## 💡 Design Decisions

See [ARCHITECTURE.md](ARCHITECTURE.md) for detailed explanations of every key decision:
why Axum over Actix-web, why SQLx over Diesel, the index strategy, connection pool sizing,
and how to scale horizontally.

---

## 📁 Project Structure

```
src/
├── main.rs          # Router assembly, Tokio runtime, graceful shutdown
├── config.rs        # Env-driven configuration (dotenvy)
├── errors.rs        # Unified AppError → HTTP response mapping
├── state.rs         # Shared AppState (PgPool, Redis, Config)
├── handlers/        # One module per resource (menu, orders, tables, analytics, health)
├── models/          # SQLx FromRow structs + request/response types
├── middleware/      # Auth (JWT), rate limiter (Redis), tracing
└── db/              # Pool creation + migration runner
migrations/          # Versioned SQL migrations (sqlx::migrate!)
k6/                  # Load test scripts (smoke, load, stress)
docker/              # Multi-stage Dockerfile (<25 MB final image)
.github/workflows/   # CI (fmt + clippy + test + build) and bench workflows
```

---

## License

MIT
