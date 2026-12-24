-- People who asked to follow a private account and wait for an answer.
CREATE TABLE follow_requests (
    target_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    requester_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (target_id, requester_id)
);
CREATE INDEX idx_follow_requests_requester ON follow_requests (requester_id);
CREATE INDEX idx_follow_requests_newest ON follow_requests (target_id, created_at DESC);
