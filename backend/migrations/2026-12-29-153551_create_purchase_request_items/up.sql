CREATE TABLE purchase_request_items (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    purchase_request_id UUID NOT NULL REFERENCES purchase_requests (id) ON DELETE CASCADE,
    product_id          UUID NOT NULL REFERENCES products (id),
    quantity            INTEGER NOT NULL CHECK (quantity > 0),
    UNIQUE (purchase_request_id, product_id)
);

CREATE INDEX idx_purchase_request_items_product ON purchase_request_items (product_id);
