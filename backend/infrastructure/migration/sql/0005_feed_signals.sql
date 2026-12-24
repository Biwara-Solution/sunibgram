-- How many different people saw a post.
ALTER TABLE threads ADD COLUMN view_count bigint NOT NULL DEFAULT 0;

-- Who saw which post. Rows go away 30 days after the last time, so a deleted post needs no link:
-- its rows are never read again.
CREATE TABLE post_seen (
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    thread_id bigint NOT NULL,
    times smallint NOT NULL DEFAULT 1,
    seconds integer NOT NULL DEFAULT 0,
    seen_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, thread_id)
);
CREATE INDEX idx_post_seen_at ON post_seen USING brin (seen_at);

-- Posts marked Not interested.
CREATE TABLE post_hidden (
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    thread_id bigint NOT NULL REFERENCES threads(thread_id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, thread_id)
);
CREATE INDEX idx_post_hidden_thread ON post_hidden (thread_id);
