CREATE INDEX idx_community_members_joined ON community_members (community_id, joined_at);
CREATE INDEX idx_user_profiles_bio_search ON user_profiles USING gin (bio gin_trgm_ops);
