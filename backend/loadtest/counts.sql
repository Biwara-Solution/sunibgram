-- Every number the app keeps must equal the rows behind it. Each line has to be 0.
SELECT 'likes' AS wrong, count(*) FROM threads t WHERE like_count <> (SELECT count(*) FROM likes l WHERE l.thread_id = t.thread_id)
UNION ALL SELECT 'replies', count(*) FROM (SELECT t.comment_count, count(c.thread_id) n FROM threads t LEFT JOIN threads c ON c.parent_id = t.thread_id GROUP BY t.thread_id) x WHERE comment_count <> n
UNION ALL SELECT 'followers', count(*) FROM users u WHERE follower_count <> (SELECT count(*) FROM follows f WHERE f.following_id = u.user_id)
UNION ALL SELECT 'following', count(*) FROM users u WHERE following_count <> (SELECT count(*) FROM follows f WHERE f.follower_id = u.user_id)
UNION ALL SELECT 'saved', count(*) FROM threads t WHERE bookmark_count <> (SELECT count(*) FROM bookmarks b WHERE b.thread_id = t.thread_id)
UNION ALL SELECT 'reposts', count(*) FROM threads t WHERE repost_count <> (SELECT count(*) FROM threads r WHERE r.original_thread_id = t.thread_id AND r.type = 'REPOST')
UNION ALL SELECT 'community members', count(*) FROM communities c WHERE member_count <> (SELECT count(*) FROM community_members m WHERE m.community_id = c.community_id)
UNION ALL SELECT 'chat members', count(*) FROM chat_rooms r WHERE member_count <> (SELECT count(*) FROM chat_room_members m WHERE m.room_id = r.room_id)
UNION ALL SELECT 'posts made twice', count(*) FROM (SELECT 1 FROM threads WHERE content LIKE 'Load %' GROUP BY user_id, content HAVING count(*) > 1) x;
