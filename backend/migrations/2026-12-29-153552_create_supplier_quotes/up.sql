CREATE TABLE supplier_quotes (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    purchase_request_id UUID NOT NULL REFERENCES purchase_requests (id) ON DELETE CASCADE,
    supplier_id         UUID NOT NULL REFERENCES suppliers (id),
    -- SupplierQuoteStatus discriminant (Requested=1, Received=2, Accepted=3, Rejected=4).
    status              SMALLINT NOT NULL DEFAULT 1,
    valid_until         DATE,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (purchase_request_id, supplier_id)
);

CREATE INDEX idx_supplier_quotes_supplier_status ON supplier_quotes (supplier_id, status);
