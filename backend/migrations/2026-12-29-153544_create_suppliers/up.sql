CREATE TABLE suppliers (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name          VARCHAR(255) NOT NULL,
    document      VARCHAR(20) UNIQUE,
    contact_email VARCHAR(255),
    contact_phone VARCHAR(50),
    -- SupplierStatus discriminant (Active=1, Inactive=2).
    status        SMALLINT NOT NULL DEFAULT 1,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_suppliers_status ON suppliers (status);
