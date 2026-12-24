-- An admin closes the account of someone who broke the rules. delete_after then lies thousands of years
-- away: that hides the account everywhere, as when its owner deletes it, but the job never deletes it.
ALTER TABLE users
    ADD COLUMN closed_at timestamptz,
    ADD COLUMN closed_by bigint REFERENCES users(user_id) ON DELETE SET NULL,
    ADD COLUMN closed_reason text,
    ADD CONSTRAINT users_closed_is_hidden CHECK (closed_at IS NULL OR delete_after IS NOT NULL);
CREATE INDEX idx_users_closed_by ON users (closed_by) WHERE closed_by IS NOT NULL;
