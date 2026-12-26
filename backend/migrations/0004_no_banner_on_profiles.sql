-- No page ever showed the banner of a person. The files wait for the job that deletes them. A version from before
-- this file cannot run after it: that is fine only because the site is not live yet.
INSERT INTO deleted_files (object_name)
SELECT banner_object_name FROM user_profiles WHERE banner_object_name <> '' ON CONFLICT DO NOTHING;
DROP TRIGGER deleted_banner ON user_profiles;
ALTER TABLE user_profiles DROP COLUMN banner_object_name;
