-- ─────────────────────────────────────────────
-- Performance indexes
-- ─────────────────────────────────────────────

-- Orders: status filter (kitchen display, order management)
CREATE INDEX IF NOT EXISTS idx_orders_status
    ON orders (status);

-- Orders: time-based queries (analytics, daily reports)
CREATE INDEX IF NOT EXISTS idx_orders_created_at
    ON orders (created_at DESC);

-- Orders: per-table queries (waiter view)
CREATE INDEX IF NOT EXISTS idx_orders_table_id
    ON orders (table_id);

-- Orders: composite for analytics (status + date range)
CREATE INDEX IF NOT EXISTS idx_orders_status_created_at
    ON orders (status, created_at DESC);

-- Menu items: category browsing
CREATE INDEX IF NOT EXISTS idx_menu_items_category
    ON menu_items (category);

-- Menu items: availability filter (most common query)
CREATE INDEX IF NOT EXISTS idx_menu_items_is_available
    ON menu_items (is_available)
    WHERE is_available = true;

-- Menu items: composite for menu listing (available items by category)
CREATE INDEX IF NOT EXISTS idx_menu_items_available_category
    ON menu_items (category, is_available);

-- Tables: status filter (host view — find free tables)
CREATE INDEX IF NOT EXISTS idx_tables_status
    ON tables (status);

-- Tables: location filter
CREATE INDEX IF NOT EXISTS idx_tables_location
    ON tables (location);

-- Orders: GIN index on JSONB items for querying popular dishes
CREATE INDEX IF NOT EXISTS idx_orders_items_gin
    ON orders USING GIN (items);
