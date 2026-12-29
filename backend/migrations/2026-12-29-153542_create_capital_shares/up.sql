CREATE TABLE capital_shares (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    member_id      UUID NOT NULL REFERENCES members (id) ON DELETE CASCADE,
    amount_cents   BIGINT NOT NULL CHECK (amount_cents > 0),
    -- CapitalSharePaymentStatus discriminant (Pending=1, Paid=2, Cancelled=3).
    payment_status SMALLINT NOT NULL DEFAULT 1,
    paid_at        TIMESTAMPTZ,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_capital_shares_member_status ON capital_shares (member_id, payment_status);
