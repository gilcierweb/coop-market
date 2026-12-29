CREATE TABLE payments (
    id                UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    member_id         UUID NOT NULL REFERENCES members (id),
    -- PaymentPurpose discriminant (CapitalShare=1, CreditSettlement=2, Order=3).
    purpose           SMALLINT NOT NULL,
    order_id          UUID REFERENCES orders (id),
    capital_share_id  UUID REFERENCES capital_shares (id),
    amount_cents      BIGINT NOT NULL CHECK (amount_cents > 0),
    -- PaymentMethod discriminant (Pix=1, Card=2, Cash=3, BankTransfer=4).
    method            SMALLINT NOT NULL,
    -- PaymentStatus discriminant (Pending=1, Confirmed=2, Failed=3, Refunded=4).
    status            SMALLINT NOT NULL DEFAULT 1,
    gateway_reference VARCHAR(255) UNIQUE,
    paid_at           TIMESTAMPTZ,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_payments_member_created_at ON payments (member_id, created_at);
CREATE INDEX idx_payments_status ON payments (status);
CREATE INDEX idx_payments_order ON payments (order_id) WHERE order_id IS NOT NULL;
CREATE INDEX idx_payments_capital_share ON payments (capital_share_id) WHERE capital_share_id IS NOT NULL;
