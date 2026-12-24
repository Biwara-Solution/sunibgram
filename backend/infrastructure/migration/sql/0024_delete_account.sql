-- Someone who deletes their account is hidden at once. After 30 days a job deletes everything they had.
ALTER TABLE users ADD COLUMN delete_after timestamptz;
CREATE INDEX idx_users_leaving ON users (user_id) WHERE delete_after IS NOT NULL;

-- What an admin answered stays when the account of the admin is gone.
ALTER TABLE event_reviews ALTER COLUMN admin_id DROP NOT NULL;
ALTER TABLE event_reviews DROP CONSTRAINT event_reviews_admin_id_fkey;
ALTER TABLE event_reviews ADD CONSTRAINT event_reviews_admin_id_fkey FOREIGN KEY (admin_id) REFERENCES users(user_id) ON DELETE SET NULL;

-- Read for every post that is deleted.
CREATE INDEX idx_community_thread_pins_thread ON community_thread_pins (thread_id);
CREATE INDEX idx_event_thread_pins_thread ON event_thread_pins (thread_id);
