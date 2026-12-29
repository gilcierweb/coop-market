CREATE TABLE supplier_quote_items (
    id                       UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    quote_id                 UUID NOT NULL REFERENCES supplier_quotes (id) ON DELETE CASCADE,
    purchase_request_item_id UUID NOT NULL REFERENCES purchase_request_items (id) ON DELETE CASCADE,
    unit_price_cents         BIGINT NOT NULL CHECK (unit_price_cents > 0),
    UNIQUE (quote_id, purchase_request_item_id)
);

CREATE INDEX idx_supplier_quote_items_request_item ON supplier_quote_items (purchase_request_item_id);
