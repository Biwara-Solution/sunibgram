-- A feed a student made: newest posts about up to five topics or by chosen people. The posts are
-- found when the feed is read, so a new post costs nothing here.
CREATE TABLE feeds (
    feed_id bigserial PRIMARY KEY,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    name varchar(40) NOT NULL,
    topics jsonb NOT NULL DEFAULT '[]',
    is_public boolean NOT NULL DEFAULT false,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX uniq_feeds_user_name ON feeds (user_id, lower(name));
COMMENT ON TABLE feeds IS 'Feeds that students made from topics and people.';

CREATE TABLE feed_people (
    feed_id bigint NOT NULL REFERENCES feeds(feed_id) ON DELETE CASCADE,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    PRIMARY KEY (feed_id, user_id)
);
CREATE INDEX idx_feed_people_user ON feed_people (user_id);
COMMENT ON TABLE feed_people IS 'Whose posts a feed shows.';

CREATE TABLE feed_followers (
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    feed_id bigint NOT NULL REFERENCES feeds(feed_id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, feed_id)
);
CREATE INDEX idx_feed_followers_feed ON feed_followers (feed_id);
COMMENT ON TABLE feed_followers IS 'Who added a feed that someone else shares.';

-- "following", "faculty" and feed ids, in the order the student gave them. What is missing comes last.
ALTER TABLE user_settings
    ADD COLUMN feed_order jsonb NOT NULL DEFAULT '[]';
