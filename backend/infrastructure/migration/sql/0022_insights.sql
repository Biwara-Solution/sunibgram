-- How many people saw a post, by day and by the place where they first saw it. Only totals, so the
-- author never learns who. Rows in post_seen go away after 30 days, these stay.
CREATE TABLE post_views (
    thread_id bigint NOT NULL REFERENCES threads(thread_id) ON DELETE CASCADE,
    day date NOT NULL,
    place varchar(10) NOT NULL,
    author_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    views integer NOT NULL,
    PRIMARY KEY (thread_id, day, place)
);
CREATE INDEX idx_post_views_author_day ON post_views (author_id, day);
COMMENT ON TABLE post_views IS 'How many people saw a post, by day and place.';

-- The same person counts once, so the row that says they saw the post also says what they did next.
ALTER TABLE post_seen
    ADD COLUMN opened_profile boolean NOT NULL DEFAULT false,
    ADD COLUMN followed boolean NOT NULL DEFAULT false;

ALTER TABLE threads
    ADD COLUMN profile_visits integer NOT NULL DEFAULT 0,
    ADD COLUMN follows_from integer NOT NULL DEFAULT 0;
