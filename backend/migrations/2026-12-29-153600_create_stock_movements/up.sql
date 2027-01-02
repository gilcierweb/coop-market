CREATE TABLE stock_movements (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    product_id          UUID NOT NULL REFERENCES products (id),
    -- StockMovementType discriminant (PurchaseReceipt=1, OrderReserved=2,
    -- OrderReleased=3, AdjustmentIn=4, AdjustmentOut=5).
    movement_type       SMALLINT NOT NULL,
    -- Quantity positivity is enforced by the InventoryService in the app
    -- layer; business rules do not live in database CHECK constraints.
    quantity            INTEGER NOT NULL,
    order_id            UUID REFERENCES orders (id),
    purchase_request_id UUID REFERENCES purchase_requests (id),
    reference_note      TEXT,
    created_by          UUID NOT NULL REFERENCES users (id),
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_stock_movements_product_created_at ON stock_movements (product_id, created_at);
CREATE INDEX idx_stock_movements_order ON stock_movements (order_id) WHERE order_id IS NOT NULL;
CREATE INDEX idx_stock_movements_purchase_request ON stock_movements (purchase_request_id) WHERE purchase_request_id IS NOT NULL;
