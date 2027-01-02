CREATE TABLE products (
    id                 UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    unit_id            UUID NOT NULL REFERENCES units (id),
    category_id        UUID NOT NULL REFERENCES categories (id),
    supplier_id        UUID REFERENCES suppliers (id) ON DELETE SET NULL,
    name               VARCHAR(255) NOT NULL,
    description        TEXT,
    -- UnitOfMeasure discriminant (Kg=1, G=2, L=3, Ml=4, Unit=5, Pack=6,
    -- Dozen=7, Box=8), per ADR-012.
    unit_of_measure    SMALLINT NOT NULL,
    market_price_cents BIGINT NOT NULL,
    cost_price_cents   BIGINT,
    discount_percent   SMALLINT NOT NULL,
    -- EAN-13, UPC-A and EAN-14 are 12 to 14 digits.
    barcode            VARCHAR(14),
    brand              VARCHAR(255),
    expires_on         DATE,
    stock_quantity     INTEGER NOT NULL DEFAULT 0,
    min_stock_quantity INTEGER NOT NULL DEFAULT 0,
    -- ProductStatus discriminant (Active=1, Inactive=2).
    status             SMALLINT NOT NULL DEFAULT 1,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at         TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Business rules do not live in the database: value ranges (price, discount,
-- stock) and the member-price formula are enforced and computed by the Rust
-- application. The FK constraints stay because referential integrity is data
-- integrity, not a business rule.

CREATE INDEX idx_products_unit_category_status ON products (unit_id, category_id, status);
CREATE INDEX idx_products_unit_stock ON products (unit_id, stock_quantity);
CREATE INDEX idx_products_category ON products (category_id);
CREATE INDEX idx_products_supplier ON products (supplier_id) WHERE supplier_id IS NOT NULL;
-- Products registrable without a barcode, two products never share one.
CREATE UNIQUE INDEX idx_products_barcode ON products (barcode) WHERE barcode IS NOT NULL;
