CREATE TABLE surplus_distributions (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    surplus_id   UUID NOT NULL REFERENCES surpluses (id) ON DELETE CASCADE,
    member_id    UUID NOT NULL REFERENCES members (id),
    amount_cents BIGINT NOT NULL CHECK (amount_cents >= 0),
    paid_at      TIMESTAMPTZ,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (surplus_id, member_id)
);

CREATE INDEX idx_surplus_distributions_surplus ON surplus_distributions (surplus_id);
CREATE INDEX idx_surplus_distributions_member ON surplus_distributions (member_id);
