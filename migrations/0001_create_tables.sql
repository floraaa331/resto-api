-- Enable UUID generation
CREATE EXTENSION IF NOT EXISTS "pgcrypto";

-- ─────────────────────────────────────────────
-- Tables (restaurant physical tables)
-- ─────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS tables (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    number      INT  UNIQUE NOT NULL,
    capacity    INT  NOT NULL CHECK (capacity > 0),
    status      VARCHAR(20) NOT NULL DEFAULT 'free'
                    CHECK (status IN ('free', 'occupied', 'reserved', 'cleaning')),
    location    VARCHAR(50) CHECK (location IN ('main_hall', 'terrace', 'vip')),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ─────────────────────────────────────────────
-- Menu items
-- ─────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS menu_items (
    id                        UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name                      VARCHAR(255) NOT NULL,
    description               TEXT,
    price                     NUMERIC(10, 2) NOT NULL CHECK (price >= 0),
    category                  VARCHAR(100) NOT NULL,
    is_available              BOOLEAN NOT NULL DEFAULT true,
    preparation_time_minutes  INT NOT NULL DEFAULT 15 CHECK (preparation_time_minutes >= 0),
    image_url                 TEXT,
    created_at                TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ─────────────────────────────────────────────
-- Orders
-- ─────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS orders (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    table_id      UUID NOT NULL REFERENCES tables(id) ON DELETE RESTRICT,
    status        VARCHAR(20) NOT NULL DEFAULT 'pending'
                      CHECK (status IN ('pending', 'confirmed', 'preparing', 'ready', 'delivered', 'cancelled')),
    items         JSONB NOT NULL DEFAULT '[]',
    total_amount  NUMERIC(10, 2) NOT NULL CHECK (total_amount >= 0),
    notes         TEXT,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ─────────────────────────────────────────────
-- Auto-update updated_at trigger
-- ─────────────────────────────────────────────
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER orders_updated_at
    BEFORE UPDATE ON orders
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- ─────────────────────────────────────────────
-- Seed restaurant tables (10 tables)
-- ─────────────────────────────────────────────
INSERT INTO tables (number, capacity, status, location) VALUES
    (1,  2,  'free', 'main_hall'),
    (2,  2,  'free', 'main_hall'),
    (3,  4,  'free', 'main_hall'),
    (4,  4,  'free', 'main_hall'),
    (5,  6,  'free', 'main_hall'),
    (6,  4,  'free', 'terrace'),
    (7,  4,  'free', 'terrace'),
    (8,  6,  'free', 'terrace'),
    (9,  8,  'free', 'vip'),
    (10, 10, 'free', 'vip')
ON CONFLICT (number) DO NOTHING;
