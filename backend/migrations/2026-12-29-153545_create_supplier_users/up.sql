CREATE TABLE supplier_users (
    user_id     UUID PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    supplier_id UUID NOT NULL REFERENCES suppliers (id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_supplier_users_supplier ON supplier_users (supplier_id);
