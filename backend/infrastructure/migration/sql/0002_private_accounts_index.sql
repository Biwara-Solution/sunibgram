-- Every list of posts asks which authors are private. Few are, so the index stays small.
CREATE INDEX idx_user_settings_private ON user_settings (user_id) WHERE is_private;
