CREATE TABLE purchase_requests (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    created_by UUID NOT NULL REFERENCES users (id),
    -- PurchaseRequestStatus discriminant (Draft=1, Quoting=2, Awarded=3,
    -- Received=4, Cancelled=5).
    status     SMALLINT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_purchase_requests_status ON purchase_requests (status);
CREATE INDEX idx_purchase_requests_created_by ON purchase_requests (created_by);
