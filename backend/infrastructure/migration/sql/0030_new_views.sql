-- A popular post is seen by everybody at once. Adding to its counter in every request made all of
-- them wait for one row, so a request only adds a line here and a job adds the lines up.
CREATE TABLE new_views (
    thread_id bigint NOT NULL,
    day date NOT NULL,
    place text NOT NULL
);
COMMENT ON TABLE new_views IS 'First views that are not in threads.view_count and post_views yet. Emptied every minute.';
