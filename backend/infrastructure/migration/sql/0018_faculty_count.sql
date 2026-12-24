-- Counted when an admin asks for it. Keeping the number up to date cleared the cached profiles of everyone.
ALTER TABLE faculties DROP COLUMN total_users;
COMMENT ON TABLE faculties IS 'Faculties that students can pick.';
