-- 10,000 students, 200,000 posts. Only for an empty test database that the server has started on once.
BEGIN;
-- The rows fit together already, so the checks of the links are left out. Needs a superuser.
SET LOCAL session_replication_role = replica;
SET LOCAL synchronous_commit = off;
INSERT INTO users (user_id, name, user_name, email, password, role_id, faculty_id, is_private, onboarding_completed, terms_accepted, created_at)
SELECT 1000 + i, 'Student ' || i, 'student_' || i, 'student' || i || '@binus.ac.id', '-', (SELECT role_id FROM roles WHERE name = 'user'),
    f.faculty_id, i % 20 = 0, true, true, now() - interval '90 days'
FROM generate_series(1, 10000) i
JOIN (SELECT faculty_id, row_number() OVER (ORDER BY faculty_id) - 1 AS n, count(*) OVER () AS total FROM faculties) f ON f.n = i % f.total;
INSERT INTO user_settings (user_id) SELECT 1000 + i FROM generate_series(1, 10000) i;
INSERT INTO user_profiles (user_id, bio, faculty_location_id)
SELECT 1000 + i, 'Bio of ' || i, l.id FROM generate_series(1, 10000) i
JOIN (SELECT id, row_number() OVER (ORDER BY id) - 1 AS n, count(*) OVER () AS total FROM faculty_locations) l ON l.n = i % l.total;

-- About 40 people each. Low numbers have many followers.
INSERT INTO follows (follower_id, following_id, created_at)
SELECT me, other, now() - random() * interval '80 days'
FROM (SELECT 1000 + i AS me, 1001 + floor(10000 * power(random(), 2))::int AS other FROM generate_series(1, 10000) i, generate_series(1, 40)) pair
WHERE me <> other ON CONFLICT DO NOTHING;

INSERT INTO communities (community_id, user_id, name, category_id, visibility, created_at)
SELECT i, 1000 + i, 'Community ' || i, (SELECT id FROM categories LIMIT 1), CASE WHEN i % 5 = 0 THEN 'PRIVATE' ELSE 'PUBLIC' END, now() FROM generate_series(1, 60) i;
INSERT INTO community_members (community_id, user_id, role, joined_at, admin_since) SELECT i, 1000 + i, 'ADMIN', now(), now() FROM generate_series(1, 60) i;
INSERT INTO community_members (community_id, user_id, joined_at)
SELECT 1 + floor(60 * random())::int, 1000 + i, now() FROM generate_series(1, 10000) i, generate_series(1, 3) ON CONFLICT DO NOTHING;

-- 140,000 posts and 60,000 replies over 90 days, a fifth of them in the last week.
INSERT INTO threads (thread_id, user_id, content, community_id, created_at)
SELECT i, 1001 + floor(10000 * power(random(), 1.5))::int, 'Post ' || i || ' about ' || (ARRAY['exams', 'coffee', 'the library', 'football', 'coding', 'music', 'the canteen', 'group work'])[1 + i % 8],
    CASE WHEN i % 6 = 0 THEN 1 + i % 60 END, now() - CASE WHEN i % 5 = 0 THEN random() * interval '7 days' ELSE random() * interval '90 days' END
FROM generate_series(1, 140000) i;
INSERT INTO threads (thread_id, type, user_id, content, parent_id, root_id, community_id, created_at)
SELECT 140000 + i, 'REPLY', 1001 + floor(10000 * random())::int, 'Reply ' || i, p.thread_id, p.thread_id, p.community_id, p.created_at + (now() - p.created_at) * random()
FROM generate_series(1, 60000) i JOIN threads p ON p.thread_id = 1 + (i * 7919) % 140000;
SELECT setval('threads_thread_id_seq', 200000), setval('users_user_id_seq', 11000), setval('communities_community_id_seq', 60);
INSERT INTO hashtags (id, name) SELECT i, 'topic' || i FROM generate_series(1, 200) i;
SELECT setval('hashtags_id_seq', 200);
INSERT INTO thread_hashtags (thread_id, hashtag_id) SELECT i, 1 + floor(200 * power(random(), 2))::int FROM generate_series(1, 140000, 3) i;

INSERT INTO likes (user_id, thread_id, created_at)
SELECT 1001 + floor(10000 * random())::int, t.thread_id, t.created_at + (now() - t.created_at) * random()
FROM threads t, generate_series(1, 5) WHERE random() < 0.8 ON CONFLICT DO NOTHING;

-- The numbers that the app keeps next to a post, person and community.
UPDATE threads t SET like_count = COALESCE(l.n, 0), comment_count = COALESCE(c.n, 0), view_count = COALESCE(l.n, 0) * 9 + 5
FROM threads x LEFT JOIN (SELECT thread_id, count(*) n FROM likes GROUP BY 1) l ON l.thread_id = x.thread_id
LEFT JOIN (SELECT parent_id, count(*) n FROM threads WHERE parent_id IS NOT NULL GROUP BY 1) c ON c.parent_id = x.thread_id
WHERE x.thread_id = t.thread_id;
UPDATE users u SET follower_count = (SELECT count(*) FROM follows WHERE following_id = u.user_id),
    following_count = (SELECT count(*) FROM follows WHERE follower_id = u.user_id);
UPDATE communities c SET member_count = (SELECT count(*) FROM community_members m WHERE m.community_id = c.community_id);

-- The sessions that students.js uses.
INSERT INTO sessions (id, user_id, valid_until)
SELECT 'load-' || user_id, user_id, now() + interval '1 day' FROM users WHERE user_id > 1000;

-- What makes the lists of messages, notices, seen posts and events as long as in real use.
INSERT INTO chat_rooms (room_id, type, pair_key, member_count, encrypted_key)
SELECT i, 'private', (1001 + (i - 1) % 9000) || ':' || (1001 + (i - 1) % 9000 + 1 + (i - 1) / 9000), 2, :'room_key' FROM generate_series(1, 45000) i;
SELECT setval('chat_rooms_room_id_seq', 45000);
INSERT INTO chat_room_members (room_id, user_id) SELECT room_id, unnest(string_to_array(pair_key, ':')::bigint[]) FROM chat_rooms;
INSERT INTO chats (room_id, sender_id, message, created_at)
SELECT r.room_id, split_part(r.pair_key, ':', 1 + n % 2)::bigint, :'message', now() - (10 - n) * interval '1 hour'
FROM chat_rooms r, generate_series(1, 10) n ORDER BY n, r.room_id;
INSERT INTO notifications (type, sender_user_id, recipient_user_id, reference_id, created_at)
SELECT DISTINCT ON (t.user_id, t.thread_id) 'like', l.user_id, t.user_id, t.thread_id, l.created_at
FROM likes l JOIN threads t USING (thread_id) WHERE t.created_at > now() - interval '30 days' AND l.user_id <> t.user_id;
INSERT INTO post_seen (user_id, thread_id, seen_at)
SELECT 1001 + floor(10000 * random())::int, 1 + floor(140000 * random())::int, now() - random() * interval '30 days'
FROM generate_series(1, 1000000) ON CONFLICT DO NOTHING;
INSERT INTO bookmarks (user_id, thread_id, created_at)
SELECT 1001 + floor(10000 * random())::int, 1 + floor(140000 * random())::int, now() - random() * interval '30 days'
FROM generate_series(1, 100000) ON CONFLICT DO NOTHING;
UPDATE threads t SET bookmark_count = b.n FROM (SELECT thread_id, count(*) n FROM bookmarks GROUP BY 1) b WHERE b.thread_id = t.thread_id;
INSERT INTO events (user_id, title, description, location, status, start_time, end_time, created_at)
SELECT 1000 + i, 'Event ' || i, 'About event ' || i, 'Room ' || i, 'approved', at, at + interval '2 hours', now() - interval '20 days'
FROM (SELECT i, now() + (i - 1000) * interval '1 hour' AS at FROM generate_series(1, 2000) i) e;

COMMIT;
VACUUM ANALYZE;
