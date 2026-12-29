CREATE TABLE kyc_documents (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    verification_id UUID NOT NULL REFERENCES kyc_verifications (id) ON DELETE CASCADE,
    -- KycDocumentType discriminant (NationalId=1, ProofOfAddress=2, Selfie=3).
    document_type   SMALLINT NOT NULL,
    storage_key     TEXT NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_kyc_documents_verification ON kyc_documents (verification_id);
