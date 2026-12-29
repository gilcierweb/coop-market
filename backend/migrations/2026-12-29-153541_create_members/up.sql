CREATE TABLE members (
    id                UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id           UUID NOT NULL UNIQUE REFERENCES users (id) ON DELETE CASCADE,
    unit_id           UUID NOT NULL REFERENCES units (id),
    membership_number VARCHAR(50) NOT NULL UNIQUE,
    -- MemberStatus discriminant (Pending=1, Active=2, Delinquent=3,
    -- Suspended=4, Terminated=5). The Rust enum is the source of truth.
    status            SMALLINT NOT NULL DEFAULT 1,
    joined_at         DATE,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_members_unit_status ON members (unit_id, status);
CREATE INDEX idx_members_unit_id ON members (unit_id);
