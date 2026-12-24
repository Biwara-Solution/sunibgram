-- Activity shows one row for all likes of a post and one for all its reposts, and the row moves up
-- when another person does the same. The app writes the words, from the type.
ALTER TABLE notifications DROP COLUMN message;
DELETE FROM notifications WHERE type IN ('bookmark', 'chat_message') OR reference_id IS NULL;
DELETE FROM notifications old USING notifications newer
WHERE newer.id > old.id AND newer.recipient_user_id = old.recipient_user_id AND newer.type = old.type
    AND newer.reference_id = old.reference_id
    AND (old.type IN ('like', 'repost') OR newer.sender_user_id = old.sender_user_id);
UPDATE notifications SET created_at = now() WHERE created_at IS NULL;
ALTER TABLE notifications ALTER COLUMN reference_id SET NOT NULL, ALTER COLUMN created_at SET NOT NULL;
CREATE UNIQUE INDEX uq_notifications_post ON notifications (recipient_user_id, type, reference_id)
    WHERE type IN ('like', 'repost');
CREATE UNIQUE INDEX uq_notifications_person ON notifications (recipient_user_id, type, reference_id, sender_user_id)
    WHERE type NOT IN ('like', 'repost');

-- The newest like of a post is read for its row in Activity.
CREATE INDEX idx_likes_thread_recent ON likes (thread_id, created_at DESC);
DROP INDEX idx_likes_thread;

-- Everything after activity_read_at is new.
ALTER TABLE user_settings
    ADD COLUMN activity_read_at timestamptz NOT NULL DEFAULT now(),
    ADD COLUMN like_notices boolean NOT NULL DEFAULT true;
