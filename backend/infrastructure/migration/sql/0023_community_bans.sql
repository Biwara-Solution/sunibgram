-- Someone who was removed can join again. Someone who was banned cannot, until an admin lifts the ban.
CREATE TABLE community_bans (
    community_id bigint NOT NULL REFERENCES communities(community_id) ON DELETE CASCADE,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    banned_by bigint REFERENCES users(user_id) ON DELETE SET NULL,
    reason varchar(200) NOT NULL DEFAULT '',
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (community_id, user_id)
);
CREATE INDEX idx_community_bans_list ON community_bans (community_id, created_at DESC, user_id);
CREATE INDEX idx_community_bans_user ON community_bans (user_id);
CREATE INDEX idx_community_bans_banned_by ON community_bans (banned_by);
COMMENT ON TABLE community_bans IS 'Who may not come back to a community, and why.';
