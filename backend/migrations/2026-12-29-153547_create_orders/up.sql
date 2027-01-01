CREATE TABLE orders (
    id                 UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    member_id          UUID NOT NULL REFERENCES members (id),
    unit_id            UUID NOT NULL REFERENCES units (id),
    -- OrderStatus discriminant (Open=1, Confirmed=2, PickedUp=3, Cancelled=4).
    status             SMALLINT NOT NULL DEFAULT 1,
    -- PaymentMethod discriminant (Upfront=1, MutualCredit=2, Pix=3).
    payment_method     SMALLINT NOT NULL,
    total_amount_cents BIGINT NOT NULL DEFAULT 0 CHECK (total_amount_cents >= 0),
    created_at         TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at         TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    -- Short Crockford code presented by the member and checked at pickup.
    pickup_code        VARCHAR(12) NOT NULL
);

CREATE INDEX idx_orders_member_created_at ON orders (member_id, created_at);
CREATE INDEX idx_orders_unit_status ON orders (unit_id, status);
CREATE UNIQUE INDEX idx_orders_pickup_code ON orders (pickup_code);
