-- From archived_at on, only the author finds the post, in their archive. A 24-hour post gets a time
-- one day ahead when it is made, so nothing has to run when it ends.
-- archive_rule says why: the author did it, its age did, or it was a 24-hour post. "never" is a post
-- that was put back, so its age does not archive it again.
ALTER TABLE threads
    ADD COLUMN archived_at timestamptz,
    ADD COLUMN archive_rule varchar(8),
    ADD CONSTRAINT chk_threads_archive_rule CHECK (archive_rule IN ('author', 'age', 'day', 'never'));

-- 0 is off.
ALTER TABLE user_settings
    ADD COLUMN archive_after_days smallint NOT NULL DEFAULT 0,
    ADD CONSTRAINT chk_user_settings_archive_after CHECK (archive_after_days IN (0, 30, 90, 365));
