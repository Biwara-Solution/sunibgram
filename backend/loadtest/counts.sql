-- Every number the app keeps must equal the rows behind it. Each row of the answer is one that does not.
-- The tests use this file too.
SELECT 'followers' AS wrong FROM users u WHERE follower_count <> (SELECT count(*) FROM follows f WHERE f.following_id = u.user_id)
UNION ALL SELECT 'following' FROM users u
    WHERE following_count <> (SELECT count(*) FROM follows f WHERE f.follower_id = u.user_id)
UNION ALL SELECT 'likes of ' || thread_id FROM threads t
    WHERE like_count <> (SELECT count(*) FROM likes l WHERE l.thread_id = t.thread_id)
UNION ALL SELECT 'saves of ' || thread_id FROM threads t
    WHERE bookmark_count <> (SELECT count(*) FROM bookmarks b WHERE b.thread_id = t.thread_id)
UNION ALL SELECT 'reposts of ' || thread_id FROM threads t WHERE repost_count <>
    (SELECT count(*) FROM threads r WHERE r.type = 'REPOST' AND r.original_thread_id = t.thread_id)
UNION ALL SELECT 'replies of ' || thread_id FROM threads t
    WHERE comment_count <> (SELECT count(*) FROM threads r WHERE r.parent_id = t.thread_id)
UNION ALL SELECT 'members of community ' || community_id FROM communities c
    WHERE member_count <> (SELECT count(*) FROM community_members m WHERE m.community_id = c.community_id)
UNION ALL SELECT 'members of room ' || room_id FROM chat_rooms c
    WHERE member_count <> (SELECT count(*) FROM chat_room_members m WHERE m.room_id = c.room_id)
UNION ALL SELECT 'going to ' || title FROM events e
    WHERE participant_count <> (SELECT count(*) FROM event_participants p WHERE p.event_id = e.id)
UNION ALL SELECT 'comments of a community event' FROM community_events e
    WHERE comment_count <> (SELECT count(*) FROM community_event_comments c WHERE c.community_event_id = e.id)
UNION ALL SELECT 'votes of choice ' || option_id FROM thread_poll_options o
    WHERE vote_count <> (SELECT count(*) FROM thread_poll_votes v WHERE v.option_id = o.option_id)
UNION ALL SELECT 'votes of poll ' || poll_id FROM thread_polls p
    WHERE total_votes <> (SELECT count(*) FROM thread_poll_votes v WHERE v.poll_id = p.poll_id)
UNION ALL SELECT 'a post made twice: ' || content FROM threads WHERE content LIKE 'Load %'
    GROUP BY user_id, content HAVING count(*) > 1;
