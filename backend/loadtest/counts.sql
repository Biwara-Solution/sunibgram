-- Every number the app keeps must equal the rows behind it. Each line has to be 0.
SELECT 'likes' AS wrong, count(*) FROM threads t WHERE like_count <> (SELECT count(*) FROM likes l WHERE l.thread_id = t.thread_id)
UNION ALL SELECT 'replies', count(*) FROM (SELECT t.comment_count, count(c.thread_id) n FROM threads t LEFT JOIN threads c ON c.parent_id = t.thread_id GROUP BY t.thread_id) x WHERE comment_count <> n
UNION ALL SELECT 'followers', count(*) FROM (SELECT s.follower_count, count(r.follower_id) n FROM user_stats s LEFT JOIN user_relationships r ON r.following_id = s.user_id GROUP BY s.user_id) x WHERE follower_count <> n
UNION ALL SELECT 'following', count(*) FROM (SELECT s.following_count, count(r.following_id) n FROM user_stats s LEFT JOIN user_relationships r ON r.follower_id = s.user_id GROUP BY s.user_id) x WHERE following_count <> n
UNION ALL SELECT 'posts made twice', count(*) FROM (SELECT content FROM threads WHERE content LIKE 'Load %' GROUP BY content HAVING count(*) > 1) x;
