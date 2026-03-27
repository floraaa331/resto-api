# Architecture Decision Records

This document captures the key design decisions made in RestoAPI, explaining *why* each technology and pattern was chosen — not just *what* was chosen.

---

## 1. Why Axum, not Actix-web?

Both are excellent, but Axum wins on **ergonomics and ecosystem cohesion**:

| Concern | Axum | Actix-web |
|---------|------|-----------|
| Middleware | Tower ecosystem — composable, typed | Custom system, less composable |
| Extractors | Type-safe, declarative | Similar, but more boilerplate |
| Error handling | `IntoResponse` trait — clean | Actor model adds friction |
| Ecosystem | `tower-http` batteries included | Own ecosystem |
| Runtime | Tokio-native | Tokio-native |

The Tower ecosystem gives us `TraceLayer`, `CompressionLayer`, `TimeoutLayer`, `CorsLayer`, and `SetRequestIdLayer` for free — all battle-tested and composable via `ServiceBuilder`.

---

## 2. Why SQLx, not Diesel?

**SQLx is async-native and uses compile-time query verification without a DSL.**

- Diesel is synchronous at its core (the async layer is a wrapper). In a high-load Tokio server, blocking the thread pool degrades throughput.
- SQLx's `query!` macro verifies SQL at **compile time** against a live database (or offline `.sqlx/` snapshots), giving the safety of an ORM without a DSL to learn.
- Raw SQL is more expressive for complex analytics queries (window functions, JSONB operators, CTEs) that ORMs render awkward.

---

## 3. Connection Pooling Strategy

```
DB_MAX_CONNECTIONS = 20   (default PostgreSQL max_connections = 100)
DB_MIN_CONNECTIONS = 5    (always-warm connections for burst traffic)
```

**Why 20 max?**
- PostgreSQL spawns a backend process per connection. Each takes ~5–10 MB of RAM.
- 20 connections × 5–10 MB = 100–200 MB on the DB host — acceptable.
- Under high load the pool queues rather than creating new connections, preventing "too many connections" errors.
- For horizontal scaling: each API replica gets its own pool. With 3 replicas × 20 = 60 connections, still well within PostgreSQL limits.

**Connection acquisition timeout:** 5 seconds. If the pool is exhausted for 5s, the request fails fast (503) rather than queuing indefinitely, protecting the server from cascading slowdowns.

---

## 4. Redis Caching Design

Two caching patterns are used:

### 4a. Menu Cache (`menu:all`, TTL 60s)
The menu changes infrequently (admin operations). Serving it from Redis means:
- Zero DB queries on ~40% of all traffic (the most common read path).
- At 2,000 RPS, that's ~800 RPS never hitting PostgreSQL.
- **Invalidation:** Write-through invalidation on any menu mutation. No stale reads.

### 4b. Analytics Cache (`analytics:summary:{date}`, TTL 30s)
The summary aggregates all of today's orders — an expensive query at scale.
- 30-second TTL is a deliberate trade-off: managers see data that's at most 30s stale, while the DB is shielded from repeated full-table scans.

### 4c. Rate Limiting (`rate_limit:{ip}`)
Redis INCR + EXPIRE implements a fixed-window counter (sliding window approximation):
- **Atomic INCR:** no race conditions, no distributed lock needed.
- **TTL = 60s:** the window resets automatically; Redis handles expiry.
- **Fail-open:** if Redis is unavailable, the request passes. Availability > perfect rate limiting.

---

## 5. JWT Authentication Design

- Tokens are stateless: no server-side session storage needed.
- **24-hour expiry** suits a restaurant context (shift-based, not consumer-facing).
- The `restaurant_secret` acts as a "master password" for admin JWT issuance.
- In production, replace with a proper identity provider (e.g. Auth0, Keycloak).

The middleware is applied at the **router level** via `middleware::from_fn_with_state`, which means:
- Only protected route groups run the auth check — public routes (health, menu read) have zero overhead.
- The auth check is pure async, non-blocking.

---

## 6. Error Handling Strategy

All errors flow through a single `AppError` enum that implements `IntoResponse`. Benefits:
- **Consistent JSON shape** across all errors — clients have one error format to parse.
- **`thiserror` derives** make error creation zero-boilerplate.
- **Automatic `#[from]` conversions** for `sqlx::Error` and `redis::RedisError` — the `?` operator just works.
- **No `unwrap()`** in any handler — panics don't kill the async runtime.

---

## 7. Index Strategy

```sql
-- High-cardinality lookups
idx_orders_status          -- kitchen display: WHERE status = 'preparing'
idx_orders_created_at      -- analytics: WHERE created_at >= CURRENT_DATE
idx_orders_table_id        -- waiter view: WHERE table_id = $1

-- Composite for analytics (covers most WHERE + ORDER BY patterns)
idx_orders_status_created_at

-- Menu reads (the most frequent query)
idx_menu_items_available_category  -- partial + category filter

-- JSONB for popular dishes query
idx_orders_items_gin       -- GIN on items JSONB — supports @>, ?, etc.
```

The GIN index on `orders.items` is critical for the popular dishes analytics query, which unnests the JSONB array and groups by `menu_item_id`.

---

## 8. Horizontal Scaling

The API is **fully stateless** — no in-process caches, no sticky sessions.

```
                    ┌─────────────────────────────┐
Internet ──► LB ──► │  API replica 1  (port 8080) │
                    │  API replica 2  (port 8080) │ ──► PostgreSQL (shared)
                    │  API replica N  (port 8080) │ ──► Redis (shared)
                    └─────────────────────────────┘
```

- **Load balancer:** Nginx, Caddy, or cloud ALB — no sticky sessions required.
- **Rate limiting:** Redis-based, so all replicas share the same counters.
- **Caching:** Redis-based, so cache invalidation from any replica is effective globally.
- **Migrations:** Run once at startup; idempotent (SQLx uses a `_sqlx_migrations` lock table).

---

## 9. Graceful Shutdown

On SIGTERM/SIGINT:
1. Axum stops accepting new connections.
2. In-flight requests are allowed to complete (up to the request timeout).
3. When `main` returns, the `PgPool` and Redis `ConnectionManager` drop gracefully, closing all connections cleanly.

This prevents connection leaks and data corruption when deploying new versions in rolling fashion.

---

## 10. Observability

Every request gets an `X-Request-Id` (UUID v4) via `tower-http`'s `SetRequestIdLayer`. This ID is:
- Propagated back to the client in the response headers.
- Attached to the tracing span for the duration of the request.
- Included in all `tracing::info!` / `tracing::error!` calls within that request.

In production, feed the JSON logs into a log aggregator (Loki, CloudWatch, Datadog) and correlate issues using the request ID.
