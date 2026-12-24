-- Times were stored as typed, as if the campus was in UTC. "Now" and "over" were 7 hours late.
UPDATE events SET start_time = start_time - interval '7 hours', end_time = end_time - interval '7 hours';
UPDATE community_events SET start_time = start_time - interval '7 hours', end_time = end_time - interval '7 hours';

-- An event has one document, and it is in docs.
UPDATE events SET docs = jsonb_build_array(jsonb_build_object('object_name', attachment_object_name))
    WHERE attachment_object_name <> '' AND COALESCE(docs, '[]') = '[]';

-- Only the list of popular events read these counts, and the app has no such list any more.
ALTER TABLE events
    DROP COLUMN attachment_object_name,
    DROP COLUMN thread_count, DROP COLUMN like_count, DROP COLUMN repost_count, DROP COLUMN share_count,
    DROP COLUMN week_thread_count, DROP COLUMN week_like_count, DROP COLUMN week_repost_count, DROP COLUMN week_share_count;
DROP INDEX idx_events_status;
DROP TABLE user_event_pins;
ALTER TABLE thread_events DROP COLUMN is_official;

-- It counted people who posted, not people who joined.
UPDATE event_participants SET joined_at = now() WHERE joined_at IS NULL;
ALTER TABLE event_participants ALTER COLUMN joined_at SET DEFAULT now(), ALTER COLUMN joined_at SET NOT NULL;
-- The start time that the reminder was sent for, so a new day gets a new reminder.
ALTER TABLE event_participants ADD COLUMN reminded_for timestamptz;
UPDATE events SET participant_count = (SELECT count(*) FROM event_participants p WHERE p.event_id = events.id);
CREATE INDEX idx_event_participants_event ON event_participants (event_id);

-- Notices about an event point at event_id, because the id of an event is not a number.
ALTER TABLE notifications ADD COLUMN event_id varchar(36) REFERENCES events(id) ON DELETE CASCADE;
ALTER TABLE notifications ALTER COLUMN reference_id DROP NOT NULL;
ALTER TABLE notifications ADD CONSTRAINT chk_notifications_about CHECK (num_nonnulls(reference_id, event_id) = 1);
CREATE UNIQUE INDEX uq_notifications_event ON notifications (event_id, type, recipient_user_id) WHERE event_id IS NOT NULL;
