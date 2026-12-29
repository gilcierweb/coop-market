CREATE TABLE surpluses (
    id                         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    unit_id                    UUID NOT NULL REFERENCES units (id),
    period_start               DATE NOT NULL,
    period_end                 DATE NOT NULL CHECK (period_end > period_start),
    total_amount_cents         BIGINT NOT NULL CHECK (total_amount_cents >= 0),
    -- DistributionCriteria discriminant (TransactionVolume=1, CapitalShare=2).
    distribution_criteria      SMALLINT NOT NULL,
    -- SurplusStatus discriminant (Calculated=1, ApprovedByAssembly=2, Distributed=3).
    status                     SMALLINT NOT NULL DEFAULT 1,
    assembly_minutes_reference TEXT,
    approved_by                UUID REFERENCES users (id),
    approved_at                TIMESTAMPTZ,
    created_at                 TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at                 TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (unit_id, period_start, period_end)
);

CREATE INDEX idx_surpluses_unit_status ON surpluses (unit_id, status);
