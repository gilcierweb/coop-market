CREATE TABLE units (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name       VARCHAR(255) NOT NULL,
    city       VARCHAR(255) NOT NULL,
    state      CHAR(2) NOT NULL,
    -- UnitStatus discriminant (Active=1, Inactive=2). The Rust enum is the
    -- source of truth; the database does not validate the value list.
    status     SMALLINT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_units_status ON units (status);
