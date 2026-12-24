-- Search counts the topics from the posts of today, so the running totals are gone.
ALTER TABLE hashtags
    DROP COLUMN thread_count, DROP COLUMN like_count, DROP COLUMN repost_count, DROP COLUMN share_count,
    DROP COLUMN week_thread_count, DROP COLUMN week_like_count, DROP COLUMN week_repost_count, DROP COLUMN week_share_count;
