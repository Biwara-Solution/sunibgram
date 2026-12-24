-- The app checked these before it saved, so two requests at the same moment both got through.

-- "Hana" and "hana" are one username: a mention finds people without looking at capitals.
-- The later account gets its number behind the name.
UPDATE users u SET user_name = left(u.user_name, 15) || '_' || u.user_id
    WHERE EXISTS (SELECT 1 FROM users o WHERE lower(o.user_name) = lower(u.user_name) AND o.user_id < u.user_id);
DROP INDEX idx_users_user_name;
CREATE UNIQUE INDEX idx_users_user_name ON users (lower(user_name));

-- Later doubles get their number behind the name.
UPDATE communities c SET name = left(c.name, 80) || ' ' || c.community_id
    WHERE EXISTS (SELECT 1 FROM communities o WHERE lower(o.name) = lower(c.name) AND o.community_id < c.community_id);
CREATE UNIQUE INDEX idx_communities_name ON communities (lower(name));

-- One open report of a person about one post or one person.
DELETE FROM reports r USING reports o WHERE r.status = 'pending' AND o.status = 'pending' AND r.reporter_id = o.reporter_id AND r.id > o.id
    AND (r.reported_post_id = o.reported_post_id OR r.about = 'person' AND o.about = 'person' AND r.reported_user_id = o.reported_user_id);
CREATE UNIQUE INDEX idx_reports_open_post ON reports (reporter_id, reported_post_id) WHERE status = 'pending';
CREATE UNIQUE INDEX idx_reports_open_person ON reports (reporter_id, reported_user_id) WHERE status = 'pending' AND about = 'person';

-- Read for every account that is deleted.
CREATE INDEX idx_chats_sender ON chats (sender_id);
CREATE INDEX idx_notifications_sender ON notifications (sender_user_id);

-- One pinned post per community and per event, and one faculty per person.
DELETE FROM community_thread_pins p USING community_thread_pins o WHERE o.community_id = p.community_id
    AND (COALESCE(o.created_at, 'epoch'), o.thread_id) > (COALESCE(p.created_at, 'epoch'), p.thread_id);
CREATE UNIQUE INDEX idx_community_thread_pins_one ON community_thread_pins (community_id);
DELETE FROM event_thread_pins p USING event_thread_pins o WHERE o.event_id = p.event_id
    AND (COALESCE(o.created_at, 'epoch'), o.thread_id) > (COALESCE(p.created_at, 'epoch'), p.thread_id);
CREATE UNIQUE INDEX idx_event_thread_pins_one ON event_thread_pins (event_id);
DELETE FROM user_faculties p USING user_faculties o WHERE o.user_id = p.user_id AND o.faculty_id > p.faculty_id;
CREATE UNIQUE INDEX idx_user_faculties_one ON user_faculties (user_id);

-- A report stays when the person who sent it deletes their account.
ALTER TABLE reports ALTER COLUMN reporter_id DROP NOT NULL;
ALTER TABLE reports DROP CONSTRAINT reports_reporter_id_fkey;
ALTER TABLE reports ADD CONSTRAINT reports_reporter_id_fkey FOREIGN KEY (reporter_id) REFERENCES users(user_id) ON DELETE SET NULL;
