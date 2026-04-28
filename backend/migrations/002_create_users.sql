-- Create active users table (optional, for tracking online users)
CREATE TABLE IF NOT EXISTS active_users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username VARCHAR(50) UNIQUE NOT NULL,
    connected_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_seen TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create index for username lookups
CREATE INDEX IF NOT EXISTS idx_active_users_username ON active_users(username);

-- Create index for last_seen
CREATE INDEX IF NOT EXISTS idx_active_users_last_seen ON active_users(last_seen DESC);
