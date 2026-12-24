-- The theme follows the device until the student picks one.
ALTER TABLE user_settings DROP CONSTRAINT chk_user_settings_theme;
ALTER TABLE user_settings ADD CONSTRAINT chk_user_settings_theme CHECK (user_theme IN ('black', 'white', 'system'));
ALTER TABLE user_settings ALTER COLUMN user_theme SET DEFAULT 'system';
