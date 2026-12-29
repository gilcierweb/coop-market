CREATE TABLE push_devices (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id      UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    -- PushPlatform discriminant (Android=1, Ios=2).
    platform     SMALLINT NOT NULL,
    push_token   TEXT NOT NULL UNIQUE,
    last_seen_at TIMESTAMPTZ,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_push_devices_user ON push_devices (user_id);
