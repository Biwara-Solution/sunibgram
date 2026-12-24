-- 10,000 students, 200,000 posts. Only for an empty test database that the backend has started on once.
BEGIN;
INSERT INTO users (user_id, name, user_name, email, password, role_id, onboarding_completed, terms_accepted, created_at)
SELECT 1000 + i, 'Student ' || i, 'student_' || i, 'student' || i || '@binus.ac.id', '-', (SELECT role_id FROM roles WHERE name = 'user'), true, true, now() - interval '90 days'
FROM generate_series(1, 10000) i;
INSERT INTO user_settings (user_id, is_private) SELECT 1000 + i, i % 20 = 0 FROM generate_series(1, 10000) i;
INSERT INTO user_profiles (user_id, bio, faculty_location_id, created_at)
SELECT 1000 + i, 'Bio of ' || i, l.id, now() FROM generate_series(1, 10000) i
JOIN (SELECT id, row_number() OVER (ORDER BY id) - 1 AS n, count(*) OVER () AS total FROM faculty_locations) l ON l.n = i % l.total;
INSERT INTO user_faculties (user_id, faculty_id)
SELECT 1000 + i, f.faculty_id FROM generate_series(1, 10000) i
JOIN (SELECT faculty_id, row_number() OVER (ORDER BY faculty_id) - 1 AS n, count(*) OVER () AS total FROM faculties) f ON f.n = i % f.total;

-- About 40 people each. Low numbers have many followers.
INSERT INTO user_relationships (follower_id, following_id, created_at)
SELECT 1000 + i, 1001 + floor(10000 * power(random(), 2))::int, now() - random() * interval '80 days'
FROM generate_series(1, 10000) i, generate_series(1, 40) ON CONFLICT DO NOTHING;
DELETE FROM user_relationships WHERE follower_id = following_id;

INSERT INTO communities (community_id, user_id, name, category_id, visibility, created_at)
SELECT i, 1000 + i, 'Community ' || i, (SELECT id FROM categories LIMIT 1), CASE WHEN i % 5 = 0 THEN 'PRIVATE' ELSE 'PUBLIC' END, now() FROM generate_series(1, 60) i;
INSERT INTO community_members (community_id, user_id, role, joined_at) SELECT i, 1000 + i, 'ADMIN', now() FROM generate_series(1, 60) i;
INSERT INTO community_members (community_id, user_id, joined_at)
SELECT 1 + floor(60 * random())::int, 1000 + i, now() FROM generate_series(1, 10000) i, generate_series(1, 3) ON CONFLICT DO NOTHING;

-- 140,000 posts and 60,000 replies over 90 days, a fifth of them in the last week.
INSERT INTO threads (thread_id, user_id, content, community_id, created_at)
SELECT i, 1001 + floor(10000 * power(random(), 1.5))::int, 'Post ' || i || ' about ' || (ARRAY['exams', 'coffee', 'the library', 'football', 'coding', 'music', 'the canteen', 'group work'])[1 + i % 8],
    CASE WHEN i % 6 = 0 THEN 1 + i % 60 END, now() - CASE WHEN i % 5 = 0 THEN random() * interval '7 days' ELSE random() * interval '90 days' END
FROM generate_series(1, 140000) i;
INSERT INTO threads (thread_id, user_id, content, parent_id, root_id, community_id, created_at)
SELECT 140000 + i, 1001 + floor(10000 * random())::int, 'Reply ' || i, p.thread_id, p.thread_id, p.community_id, p.created_at + (now() - p.created_at) * random()
FROM generate_series(1, 60000) i JOIN threads p ON p.thread_id = 1 + (i * 7919) % 140000;
SELECT setval('threads_thread_id_seq', 200000), setval('users_user_id_seq', 11000), setval('communities_community_id_seq', 60);
CREATE TEMP TABLE tags AS SELECT i AS n, gen_random_uuid() AS id FROM generate_series(1, 200) i;
INSERT INTO hashtags (id, name, created_at) SELECT id, 'topic' || n, now() FROM tags;
INSERT INTO thread_hashtags (thread_id, hashtag_id, created_at)
SELECT x.i, tags.id, now() FROM (SELECT i, 1 + floor(200 * power(random(), 2))::int AS n FROM generate_series(1, 140000, 3) i) x JOIN tags USING (n);

INSERT INTO likes (user_id, thread_id, created_at)
SELECT 1001 + floor(10000 * random())::int, t.thread_id, t.created_at + (now() - t.created_at) * random()
FROM threads t, generate_series(1, 5) WHERE random() < 0.8 ON CONFLICT DO NOTHING;

-- The numbers that the app keeps next to a post, person and community.
UPDATE threads t SET like_count = COALESCE(l.n, 0), comment_count = COALESCE(c.n, 0), view_count = COALESCE(l.n, 0) * 9 + 5
FROM threads x LEFT JOIN (SELECT thread_id, count(*) n FROM likes GROUP BY 1) l ON l.thread_id = x.thread_id
LEFT JOIN (SELECT parent_id, count(*) n FROM threads WHERE parent_id IS NOT NULL GROUP BY 1) c ON c.parent_id = x.thread_id
WHERE x.thread_id = t.thread_id;
INSERT INTO user_stats (user_id, follower_count, following_count)
SELECT 1000 + i, (SELECT count(*) FROM user_relationships WHERE following_id = 1000 + i), (SELECT count(*) FROM user_relationships WHERE follower_id = 1000 + i)
FROM generate_series(1, 10000) i;
UPDATE communities c SET member_count = (SELECT count(*) FROM community_members m WHERE m.community_id = c.community_id);

-- The sessions that students.js uses.
INSERT INTO sessions (id, user_id, valid_until)
SELECT 'load-' || user_id, user_id, now() + interval '1 day' FROM users WHERE user_id > 1000;

COMMIT;
VACUUM ANALYZE;
