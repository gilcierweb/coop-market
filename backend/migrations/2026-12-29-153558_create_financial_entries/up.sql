CREATE TABLE financial_entries (
    id                UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    member_id         UUID NOT NULL REFERENCES members (id),
    order_id          UUID REFERENCES orders (id),
    payment_id        UUID REFERENCES payments (id),
    surplus_id        UUID REFERENCES surpluses (id),
    reverses_entry_id UUID UNIQUE REFERENCES financial_entries (id),
    -- FinancialEntryType discriminant (PurchaseDebit=1, PaymentCredit=2,
    -- Reversal=3, AdjustmentCredit=4, AdjustmentDebit=5, SurplusCredit=6).
    entry_type        SMALLINT NOT NULL,
    amount_cents      BIGINT NOT NULL CHECK (amount_cents > 0),
    reference_note    TEXT,
    created_by        UUID NOT NULL REFERENCES users (id),
    created_at        TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_financial_entries_member_created_at ON financial_entries (member_id, created_at);
CREATE INDEX idx_financial_entries_order ON financial_entries (order_id) WHERE order_id IS NOT NULL;
CREATE INDEX idx_financial_entries_payment ON financial_entries (payment_id) WHERE payment_id IS NOT NULL;
CREATE INDEX idx_financial_entries_surplus ON financial_entries (surplus_id) WHERE surplus_id IS NOT NULL;
