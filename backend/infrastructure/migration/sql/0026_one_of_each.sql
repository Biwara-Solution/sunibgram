-- The app checked these before it saved, so two requests at the same moment both got through.

-- "Hana" and "hana" are one username: a mention finds people without looking at capitals.
-- The later one of two gets the first number behind its name that is free. Communities too.
DO $$
DECLARE t record; d record; fresh text; n int; taken bool;
BEGIN
    FOR t IN SELECT * FROM (VALUES
        ('users', 'user_id', 'user_name', 'user_id', 15, '_'),
        ('communities', 'community_id', 'name', 'community_id', 80, ' ')
    ) AS list(tbl, id, col, ord, longest, sep) LOOP
        FOR d IN EXECUTE format('SELECT id, name FROM (SELECT %1$I::text AS id, %2$I AS name,
                row_number() OVER (PARTITION BY lower(%2$I) ORDER BY %3$s) AS n FROM %4$I) x WHERE n > 1', t.id, t.col, t.ord, t.tbl) LOOP
            n := 1;
            LOOP
                n := n + 1;
                fresh := left(d.name, t.longest) || t.sep || n;
                EXECUTE format('SELECT EXISTS (SELECT 1 FROM %I WHERE lower(%I) = lower($1))', t.tbl, t.col) INTO taken USING fresh;
                EXIT WHEN NOT taken;
            END LOOP;
            EXECUTE format('UPDATE %I SET %I = $1 WHERE %I::text = $2', t.tbl, t.col, t.id) USING fresh, d.id;
        END LOOP;
    END LOOP;
END $$;
DROP INDEX idx_users_user_name;
CREATE UNIQUE INDEX idx_users_user_name ON users (lower(user_name));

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
