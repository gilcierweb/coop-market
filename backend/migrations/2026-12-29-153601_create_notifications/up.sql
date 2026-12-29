CREATE TABLE notifications (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id    UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    -- NotificationChannel discriminant (Email=1, Sms=2, WhatsApp=3, Push=4).
    channel    SMALLINT NOT NULL,
    -- NotificationKind discriminant (CreditLimitWarning=1, LowStock=2,
    -- OrderStatus=3, SurplusDistributed=4, MembershipStatus=5).
    kind       SMALLINT NOT NULL,
    -- NotificationStatus discriminant (Pending=1, Sent=2, Failed=3, Read=4).
    status     SMALLINT NOT NULL DEFAULT 1,
    title      VARCHAR(255) NOT NULL,
    body       TEXT NOT NULL,
    sent_at    TIMESTAMPTZ,
    read_at    TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_notifications_user_status_created_at ON notifications (user_id, status, created_at);
