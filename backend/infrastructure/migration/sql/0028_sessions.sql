CREATE TABLE sessions (
    id varchar(64) PRIMARY KEY,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    valid_until timestamptz NOT NULL
);
CREATE INDEX idx_sessions_user ON sessions (user_id);
CREATE INDEX idx_sessions_valid_until ON sessions (valid_until);
COMMENT ON TABLE sessions IS 'Where students are signed in. The id is a hash, so nobody can sign in with it.';
