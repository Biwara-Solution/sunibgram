-- Files whose row is gone or shows another file now. A job deletes them from storage and tries again
-- when storage does not answer. The database writes this list itself, so it also holds for rows that
-- go with a post, a community, a group or an account.
CREATE TABLE deleted_files (
    object_name text PRIMARY KEY,
    tries integer NOT NULL DEFAULT 0,
    created_at timestamptz NOT NULL DEFAULT now()
);
COMMENT ON TABLE deleted_files IS 'Files that a job still has to delete from storage.';

-- The first argument is the column with the name. A group photo is kept as a full address.
CREATE FUNCTION note_deleted_file() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    old_name text := to_jsonb(OLD) ->> TG_ARGV[0];
BEGIN
    IF TG_OP = 'UPDATE' AND old_name IS NOT DISTINCT FROM to_jsonb(NEW) ->> TG_ARGV[0] THEN
        RETURN NULL;
    END IF;
    IF TG_ARGV[0] = 'avatar_url' THEN
        old_name := substring(old_name FROM 'group-avatar/.*$');
    END IF;
    IF old_name <> '' THEN
        INSERT INTO deleted_files (object_name) VALUES (old_name) ON CONFLICT DO NOTHING;
    END IF;
    RETURN NULL;
END $$;

CREATE FUNCTION note_deleted_documents() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    INSERT INTO deleted_files (object_name)
        SELECT name FROM (SELECT jsonb_array_elements(OLD.docs) ->> 'object_name' AS name) old
        WHERE name <> '' AND (TG_OP = 'DELETE' OR NOT COALESCE(NEW.docs, '[]') @> jsonb_build_array(jsonb_build_object('object_name', name)))
        ON CONFLICT DO NOTHING;
    RETURN NULL;
END $$;

CREATE TRIGGER deleted_file AFTER DELETE OR UPDATE OF object_name ON thread_media FOR EACH ROW EXECUTE FUNCTION note_deleted_file('object_name');
CREATE TRIGGER deleted_file AFTER DELETE OR UPDATE OF object_name ON thread_poll_options FOR EACH ROW EXECUTE FUNCTION note_deleted_file('object_name');
CREATE TRIGGER deleted_file AFTER DELETE OR UPDATE OF object_name ON chat_media FOR EACH ROW EXECUTE FUNCTION note_deleted_file('object_name');
CREATE TRIGGER deleted_file AFTER DELETE OR UPDATE OF object_name ON feedback_media FOR EACH ROW EXECUTE FUNCTION note_deleted_file('object_name');
CREATE TRIGGER deleted_avatar AFTER DELETE OR UPDATE OF avatar_object_name ON user_profiles FOR EACH ROW EXECUTE FUNCTION note_deleted_file('avatar_object_name');
CREATE TRIGGER deleted_banner AFTER DELETE OR UPDATE OF banner_object_name ON user_profiles FOR EACH ROW EXECUTE FUNCTION note_deleted_file('banner_object_name');
CREATE TRIGGER deleted_banner AFTER DELETE OR UPDATE OF banner_object_name ON communities FOR EACH ROW EXECUTE FUNCTION note_deleted_file('banner_object_name');
CREATE TRIGGER deleted_banner AFTER DELETE OR UPDATE OF banner_object_name ON community_events FOR EACH ROW EXECUTE FUNCTION note_deleted_file('banner_object_name');
CREATE TRIGGER deleted_banner AFTER DELETE OR UPDATE OF banner_object_name ON events FOR EACH ROW EXECUTE FUNCTION note_deleted_file('banner_object_name');
CREATE TRIGGER deleted_documents AFTER DELETE OR UPDATE OF docs ON events FOR EACH ROW WHEN (jsonb_typeof(OLD.docs) = 'array') EXECUTE FUNCTION note_deleted_documents();
CREATE TRIGGER deleted_avatar AFTER DELETE OR UPDATE OF avatar_url ON chat_rooms FOR EACH ROW EXECUTE FUNCTION note_deleted_file('avatar_url');

-- What people unsent before this version. New ones are emptied at once.
DELETE FROM chat_media m USING chats c WHERE c.chat_id = m.chat_id AND c.deleted_at IS NOT NULL;
UPDATE chats SET message = NULL, gif_url = NULL, shared_thread_id = NULL WHERE deleted_at IS NOT NULL;
