# ─────────────────────────────────────────────────────────────────────────────
# Stage 1 — Build
# ─────────────────────────────────────────────────────────────────────────────
FROM rust:1.75-slim AS builder

# Install build dependencies (needed for OpenSSL → ring, libpq)
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Cache dependency compilation separately from application code.
# Copy only the manifest files first, then build a dummy main to cache deps.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs
RUN cargo build --release && rm -f target/release/deps/resto_api*

# Now copy the real source and migrations
COPY src ./src
COPY migrations ./migrations

# Build the real binary
RUN cargo build --release

# ─────────────────────────────────────────────────────────────────────────────
# Stage 2 — Runtime (minimal image)
# ─────────────────────────────────────────────────────────────────────────────
FROM debian:bookworm-slim AS runtime

# CA certificates for TLS connections (PostgreSQL, Redis over TLS)
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Create a non-root user
RUN useradd --uid 1001 --no-create-home --shell /sbin/nologin appuser

WORKDIR /app

COPY --from=builder /app/target/release/resto-api ./resto-api

# Migrations are embedded via sqlx::migrate! macro — no need to copy separately.
# If you use sqlx offline mode, copy .sqlx directory here.

RUN chown appuser:appuser ./resto-api
USER appuser

EXPOSE 8080

CMD ["./resto-api"]
