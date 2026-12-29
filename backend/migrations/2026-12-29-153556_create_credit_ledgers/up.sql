CREATE TABLE credit_ledgers (
    id                 UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    member_id          UUID NOT NULL UNIQUE REFERENCES members (id) ON DELETE CASCADE,
    credit_limit_cents BIGINT NOT NULL DEFAULT 0 CHECK (credit_limit_cents >= 0),
    balance_cents      BIGINT NOT NULL DEFAULT 0,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at         TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_credit_ledgers_balance_limit CHECK (balance_cents >= -credit_limit_cents)
);
