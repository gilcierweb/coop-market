CREATE TABLE kyc_verifications (
    id               UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    member_id        UUID NOT NULL REFERENCES members (id) ON DELETE CASCADE,
    -- KycStatus discriminant (Pending=1, Approved=2, Rejected=3).
    status           SMALLINT NOT NULL DEFAULT 1,
    reviewed_by      UUID REFERENCES users (id),
    reviewed_at      TIMESTAMPTZ,
    rejection_reason TEXT,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_kyc_verifications_member_status ON kyc_verifications (member_id, status);
CREATE INDEX idx_kyc_verifications_reviewed_by ON kyc_verifications (reviewed_by) WHERE reviewed_by IS NOT NULL;
