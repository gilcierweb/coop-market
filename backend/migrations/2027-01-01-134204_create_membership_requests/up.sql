CREATE TABLE membership_requests (
    id                UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id           UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    unit_id           UUID NOT NULL REFERENCES units (id),
    full_name         VARCHAR(120) NOT NULL,
    phone             VARCHAR(30),
    message           TEXT,
    -- MembershipRequestStatus discriminant (Pending=1, Approved=2,
    -- Rejected=3). The Rust enum is the source of truth; no CHECK here.
    status            SMALLINT NOT NULL DEFAULT 1,
    reviewed_by       UUID REFERENCES users (id),
    reviewed_at       TIMESTAMPTZ,
    rejection_reason  VARCHAR(255),
    created_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_membership_requests_status ON membership_requests (status);
CREATE INDEX idx_membership_requests_user_id ON membership_requests (user_id);
CREATE UNIQUE INDEX idx_membership_requests_one_pending
    ON membership_requests (user_id)
    WHERE status = 1;
