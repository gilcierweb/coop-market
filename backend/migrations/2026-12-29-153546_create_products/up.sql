CREATE TABLE products (
    id                 UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    unit_id            UUID NOT NULL REFERENCES units (id),
    category_id        UUID NOT NULL REFERENCES categories (id),
    supplier_id        UUID REFERENCES suppliers (id) ON DELETE SET NULL,
    name               VARCHAR(255) NOT NULL,
    -- UnitOfMeasure discriminant (Kg=1, G=2, L=3, Ml=4, Unit=5, Pack=6,
    -- Dozen=7, Box=8), per ADR-012.
    unit_of_measure    SMALLINT NOT NULL,
    market_price_cents BIGINT NOT NULL CHECK (market_price_cents > 0),
    member_price_cents BIGINT GENERATED ALWAYS AS (
        market_price_cents - (market_price_cents * discount_percent / 100)
    ) STORED,
    discount_percent   SMALLINT NOT NULL CHECK (discount_percent BETWEEN 15 AND 50),
    stock_quantity     INTEGER NOT NULL DEFAULT 0 CHECK (stock_quantity >= 0),
    min_stock_quantity INTEGER NOT NULL DEFAULT 0 CHECK (min_stock_quantity >= 0),
    -- ProductStatus discriminant (Active=1, Inactive=2).
    status             SMALLINT NOT NULL DEFAULT 1,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at         TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_products_unit_category_status ON products (unit_id, category_id, status);
CREATE INDEX idx_products_unit_stock ON products (unit_id, stock_quantity);
CREATE INDEX idx_products_category ON products (category_id);
CREATE INDEX idx_products_supplier ON products (supplier_id) WHERE supplier_id IS NOT NULL;
