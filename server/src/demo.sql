-- Demo data for development. It runs once, on a database without demo accounts, in one transaction. The
-- hashed password of every demo account is in the setting demo.password.

CREATE TEMP TABLE demo (n serial, name text, user_name text, role text, gender text, birthday date, faculty text, bio text)
    ON COMMIT DROP;
INSERT INTO demo (name, user_name, role, gender, birthday, faculty, bio) VALUES
    ('Octa', 'Octa.hi', 'admin', 'female', '2003-04-12', 'School of Computer Science', 'CS ''23 · BNCC core team · ngoding sambil ngopi ☕'),
    ('Devin', 'devin.hi', 'user', 'male', '2002-08-25', 'School of Information Systems', 'Sistem Informasi · suka bikin web random tengah malam'),
    ('chermiese', 'chermiese', 'user', 'female', '2003-02-19', 'School of Design', 'Design student · doodling > deadlines 🎨'),
    ('Aldi', 'aldi.hi', 'user', 'male', '2002-01-14', 'School of Computer Science', 'Competitive programmer wannabe · halal anime enjoyer'),
    ('Bella', 'bella.hi', 'user', 'female', '2003-06-03', 'School of Information Systems', 'SI ''23 · org freak · ketua panitia 5 acara sekaligus'),
    ('Caesar', 'caesar.hi', 'user', 'male', '2001-09-21', 'School of Accounting', 'Accounting but my heart is in basketball 🏀'),
    ('Dina', 'dina.hi', 'user', 'female', '2003-12-30', 'School of Design', 'Design · motion & illustration · commission open'),
    ('Eko', 'eko.hi', 'user', 'male', '2002-03-08', 'Faculty of Engineering', 'Engineering · robot tinkerer · solder fumes addict'),
    ('Fira', 'fira.hi', 'user', 'female', '2003-07-17', 'Faculty of Humanities', 'Humanities · debate club · will argue about anything'),
    ('Gilang', 'gilang.hi', 'user', 'male', '2001-11-02', 'School of Computing and Creative Arts', 'Creative arts · photographer · golden hour chaser 📷'),
    ('Hana', 'hana.hi', 'user', 'female', '2002-05-26', 'School of Information Systems', 'SI · UI/UX · figma is my second home'),
    ('Irfan', 'irfan.hi', 'user', 'male', '2003-10-11', 'School of Computer Science', 'CS · backend gremlin · Rust enthusiast 🦀'),
    ('Jihan', 'jihan.hi', 'user', 'female', '2002-04-05', 'BINUS Business School', 'BBS · entrepreneurship · selling matcha on campus');

INSERT INTO users (name, user_name, email, password, role_id, faculty_id, terms_accepted, onboarding_completed, created_at)
SELECT d.name, d.user_name, lower(d.name) || '@binus.ac.id', current_setting('demo.password'), r.role_id,
    f.faculty_id, true, true, now() - interval '30 days' + d.n * interval '1 hour'
FROM demo d JOIN roles r ON r.name = d.role JOIN faculties f ON f.faculty_name = d.faculty ORDER BY d.n;
INSERT INTO user_profiles (user_id, gender, birthday_date, bio, faculty_location_id)
SELECT u.user_id, d.gender, d.birthday, d.bio, (SELECT id FROM faculty_locations WHERE name = 'BINUS Kemanggisan')
FROM demo d JOIN users u USING (user_name);
INSERT INTO user_settings (user_id) SELECT u.user_id FROM demo d JOIN users u USING (user_name);

CREATE FUNCTION pg_temp.person(text) RETURNS bigint LANGUAGE sql STABLE AS 'SELECT user_id FROM public.users WHERE user_name = $1';

INSERT INTO follows (follower_id, following_id, created_at)
SELECT pg_temp.person(pair[1]), pg_temp.person(pair[2]), now() - interval '2 days' FROM (
    SELECT string_to_array(unnest(ARRAY[
        'devin.hi>Octa.hi', 'Octa.hi>devin.hi', 'bella.hi>hana.hi', 'hana.hi>bella.hi', 'chermiese>dina.hi',
        'dina.hi>chermiese', 'aldi.hi>Octa.hi', 'irfan.hi>Octa.hi', 'eko.hi>Octa.hi', 'caesar.hi>bella.hi',
        'fira.hi>bella.hi', 'gilang.hi>dina.hi', 'jihan.hi>bella.hi', 'devin.hi>irfan.hi', 'hana.hi>chermiese',
        'Octa.hi>irfan.hi', 'bella.hi>jihan.hi', 'devin.hi>bella.hi', 'devin.hi>hana.hi', 'devin.hi>dina.hi',
        'devin.hi>jihan.hi', 'devin.hi>chermiese', 'bella.hi>devin.hi', 'dina.hi>devin.hi', 'hana.hi>devin.hi',
        'gilang.hi>devin.hi', 'Octa.hi>bella.hi', 'Octa.hi>hana.hi', 'Octa.hi>dina.hi', 'Octa.hi>aldi.hi'
    ]), '>') AS pair) pairs;
UPDATE users u SET follower_count = (SELECT count(*) FROM follows WHERE following_id = u.user_id),
    following_count = (SELECT count(*) FROM follows WHERE follower_id = u.user_id);

-- Communities. The first person is the admin.
CREATE TEMP TABLE clubs (n serial, name text, category text, people text[], description text, rules text[]) ON COMMIT DROP;
INSERT INTO clubs (name, category, people, description, rules) VALUES
    ('BNCC', 'Technology', '{Octa.hi,devin.hi,irfan.hi,aldi.hi,hana.hi}', 'Bina Nusantara Computer Club, the largest IT student organization at Binus. Bootcamps, competitive programming, and tech talks.', ARRAY['Be respectful to fellow members.', 'No spam or self-promotion.', 'Share knowledge, help juniors.']),
    ('Teach For Indonesia', 'Volunteering', '{fira.hi,bella.hi,jihan.hi,dina.hi}', 'Binus social movement empowering communities through education. Volunteer, teach, and make an impact.', ARRAY['Commitment matters: show up for the kids.', 'Kindness first.']),
    ('Binus Basketball Club', 'Sports', '{caesar.hi,eko.hi,gilang.hi,aldi.hi}', 'Hoops, drills, and inter-faculty tournaments. All skill levels welcome.', ARRAY['Respect practice schedules.', 'Bring your own water bottle.']),
    ('HIMTI', 'Academic', '{irfan.hi,Octa.hi,devin.hi,hana.hi}', 'Himpunan Mahasiswa Teknik Informatika, the Informatics student association. Academic events, study groups, and networking.', ARRAY['Academic integrity always.', 'Help organize, don''t just attend.']),
    ('Binus English Club', 'Student Life', '{fira.hi,bella.hi,jihan.hi,chermiese}', 'Practice English through debates, public speaking, and casual conversation nights.', ARRAY['English only during sessions.', 'No judgment, everyone is learning.']),
    ('Binus Gaming & Esports', 'Gaming', '{aldi.hi,eko.hi,gilang.hi,devin.hi,irfan.hi}', 'Competitive and casual gaming. Valorant, MLBB, and tournament squads forming every semester.', ARRAY['No toxicity in voice chat.', 'Schedule scrims in advance.']),
    ('Binus Entrepreneurship Club', 'Career', '{jihan.hi,bella.hi,caesar.hi}', 'Build, pitch, and grow. Workshops with founders and a campus startup community.', ARRAY['Idea-friendly zone: no mocking pitches.', 'Give before you take.']),
    ('Klik! Photography Club', 'Arts', '{gilang.hi,dina.hi,chermiese,hana.hi}', 'Hunting golden hour, lighting workshops, and monthly photo challenges.', ARRAY['Credit photographers.', 'Constructive critique only.']),
    ('Binus Dance Club', 'Arts', '{dina.hi,chermiese,bella.hi,fira.hi}', 'From K-pop covers to contemporary. Weekly practice and stage performances.', ARRAY['Respect everyone''s pace.', 'Practice attendance counts.']),
    ('Nippon Club', 'Social', '{aldi.hi,irfan.hi,hana.hi,eko.hi}', 'Japanese language and culture: anime nights, JLPT study, and bunkasai events.', ARRAY['日本語 practice encouraged.', 'Be welcoming to beginners.']),
    ('Binus Robotics', 'Technology', '{eko.hi,Octa.hi,irfan.hi,devin.hi}', 'Build robots, join competitions, and break stuff (productively). Arduino to autonomous.', ARRAY['Lab safety first.', 'Document your builds.']),
    ('Binus Music Community', 'Arts', '{gilang.hi,caesar.hi,dina.hi,chermiese}', 'Jam sessions, acoustic nights, and a band-matching board for aspiring musicians.', ARRAY['Share the practice room fairly.', 'Encourage, don''t gatekeep.']);
INSERT INTO communities (user_id, name, description, category_id, member_count, created_at)
SELECT pg_temp.person(people[1]), c.name, c.description, k.id, cardinality(people), now() - interval '4 days'
FROM clubs c JOIN categories k ON k.name = c.category ORDER BY c.n;
INSERT INTO community_members (community_id, user_id, role, joined_at, admin_since)
SELECT m.community_id, pg_temp.person(p.name), CASE WHEN p.n = 1 THEN 'ADMIN' ELSE 'MEMBER' END,
    now() - interval '3 days' + p.n * interval '3 hours', CASE WHEN p.n = 1 THEN now() - interval '3 days' END
FROM clubs c JOIN communities m USING (name) CROSS JOIN unnest(c.people) WITH ORDINALITY AS p (name, n);
INSERT INTO community_rules (community_id, order_num, text)
SELECT m.community_id, r.n, r.text FROM clubs c JOIN communities m USING (name)
CROSS JOIN unnest(c.rules) WITH ORDINALITY AS r (text, n);

-- Posts, each with its answers as "who: words".
CREATE TEMP TABLE posts (n serial, author text, club text, content text, answers text[], id bigint) ON COMMIT DROP;
INSERT INTO posts (author, club, content, answers) VALUES
    ('Octa.hi', 'BNCC', 'Reminder: BNCC web dev bootcamp starts this Saturday 9AM at Anggrek. Bring your laptop and a lot of caffeine ☕ #BNCC #webdev', ARRAY['devin.hi: Finally!! been waiting for this 🔥', 'irfan.hi: Will there be a backend track too?', 'Octa.hi: @irfan.hi backend track next month, stay tuned']),
    ('devin.hi', NULL, 'spent 3 hours debugging only to find out it was a missing semicolon. peak software engineering moment 😭', ARRAY['irfan.hi: the semicolon always wins', 'aldi.hi: skill issue (affectionate)']),
    ('caesar.hi', 'Binus Basketball Club', 'Inter-faculty tournament bracket is OUT. We''re up against FoE first round. Practice tonight 7PM, no excuses 🏀 #BinusBasketball', ARRAY['eko.hi: FoE going down 💪', 'gilang.hi: can someone bring the speaker?']),
    ('dina.hi', 'Klik! Photography Club', 'Golden hour at Kemanggisan hits different. This month''s theme: ''campus after dark''. Drop your shots below 📷 #photography', ARRAY['gilang.hi: saving this theme for the long exposure walk', 'chermiese: okay now I need a new lens 🥲']),
    ('bella.hi', NULL, 'PSA: never join 5 committees in one semester. it is not a personality trait, it is a cry for help. ask me how I know.', ARRAY['jihan.hi: calling me out at 2am huh', 'hana.hi: this is so real it hurts']),
    ('fira.hi', 'Binus English Club', 'Debate night this Friday! Motion: ''This house would ban group projects.'' Pro side already winning in my heart 😌 #debate', ARRAY['bella.hi: as a serial group-project carrier, I am PRO']),
    ('eko.hi', 'Binus Robotics', 'line-follower bot finally took the corner without flying off the table. small wins. competition in 3 weeks 🤖 #robotics', ARRAY['Octa.hi: the table edge: final boss', 'irfan.hi: what''s your PID tuning lol']),
    ('hana.hi', NULL, 'redesigned the campus event app mockup in figma. accessibility-first this time. feedback welcome 🙏 #uiux #figma', ARRAY['chermiese: the spacing is so clean omg', 'devin.hi: please ship this, the real one is painful']),
    ('jihan.hi', 'Binus Entrepreneurship Club', 'selling matcha lattes near Syahdan tomorrow ☕💚 100% student-run, profits fund our pitch trip. support local founders!', ARRAY['bella.hi: reserve one for me!!', 'caesar.hi: matcha supremacy']),
    ('aldi.hi', 'Binus Gaming & Esports', 'scrims tonight 8PM. need one more for the Valorant roster. immortal+ only (jk, vibes > rank) #esports', ARRAY['eko.hi: I''m iron but I have heart', 'gilang.hi: put me in coach']),
    ('chermiese', 'Binus Dance Club', 'new K-pop cover choreo dropping next week 💃 practice was brutal but worth it. stage performance at campus festival soon!', ARRAY['dina.hi: front row reserved for me']),
    ('irfan.hi', 'HIMTI', 'study group for algorithms midterm this weekend. bringing snacks and existential dread. all welcome #HIMTI #algorithms', ARRAY['Octa.hi: the snacks are the only reason I''m coming', 'devin.hi: is dynamic programming on it 😨']),
    ('gilang.hi', NULL, 'took 400 photos at the music club jam session. 6 are usable. that''s photography baby 📸 #music #photography', '{}'),
    ('Octa.hi', NULL, 'hot take: tabs vs spaces is a solved problem and the answer is ''whatever your linter says, stop arguing about it''', ARRAY['irfan.hi: spaces. this is not up for debate.', 'devin.hi: tabs. fight me.', 'aldi.hi: I use both to watch the world burn']),
    ('fira.hi', NULL, 'humanities student here to remind the CS majors that ''just google it'' is also a research methodology, you didn''t invent it 😌', ARRAY['Octa.hi: ok this is fair']),
    ('dina.hi', 'Binus Music Community', 'acoustic night Thursday at the student lounge. open mic slots still open. come sing badly with us, no judgment 🎸', ARRAY['gilang.hi: I''ll bring the cajon', 'caesar.hi: badly is my specialty']),
    ('hana.hi', 'Nippon Club', 'JLPT N3 study session this weekend + we''re planning a bunkasai (cultural festival) for next month! 文化祭 hype 🎌', ARRAY['irfan.hi: finally putting my anime hours to use']),
    ('bella.hi', 'Teach For Indonesia', 'weekend teaching trip to the partner school was so worth it. the kids made us cards 🥺 sign up for next month''s batch!', ARRAY['fira.hi: this made my whole week', 'jihan.hi: count me in next round']),
    ('Octa.hi', NULL, 'Best place to grind code on campus?', '{}'),
    ('bella.hi', NULL, 'How many committees is too many?', '{}');
UPDATE posts SET id = nextval(pg_get_serial_sequence('threads', 'thread_id'));
INSERT INTO threads (thread_id, user_id, community_id, content, comment_count, created_at)
SELECT p.id, pg_temp.person(p.author), c.community_id, p.content, cardinality(p.answers), now() - (21 - p.n) * interval '90 minutes'
FROM posts p LEFT JOIN communities c ON c.name = p.club;
INSERT INTO threads (user_id, community_id, type, content, parent_id, root_id, created_at)
SELECT pg_temp.person(split_part(a.line, ': ', 1)), t.community_id, 'REPLY', substr(a.line, strpos(a.line, ': ') + 2), p.id, p.id,
    t.created_at + a.n * interval '15 minutes'
FROM posts p JOIN threads t ON t.thread_id = p.id CROSS JOIN unnest(p.answers) WITH ORDINALITY AS a (line, n) ORDER BY p.n, a.n;
INSERT INTO threads (user_id, type, content, original_thread_id, created_at)
SELECT pg_temp.person(r.who), 'REPOST', '', p.id, now() - interval '80 minutes'
FROM (VALUES ('hana.hi', 1), ('caesar.hi', 4), ('devin.hi', 8)) AS r (who, n) JOIN posts p USING (n);

CREATE TEMP TABLE tags ON COMMIT DROP AS
    SELECT DISTINCT p.id, lower(found.tag[1]) AS name FROM posts p CROSS JOIN regexp_matches(p.content, '#(\w+)', 'g') AS found (tag);
INSERT INTO hashtags (name) SELECT DISTINCT name FROM tags ON CONFLICT DO NOTHING;
INSERT INTO thread_hashtags (thread_id, hashtag_id) SELECT tags.id, h.id FROM tags JOIN hashtags h USING (name);

-- Every person votes, and their votes are the numbers.
INSERT INTO thread_polls (thread_id, question, ends_at, total_votes)
SELECT id, content, now() + interval '2 days', (SELECT count(*) FROM demo) FROM posts WHERE n > 18;
INSERT INTO thread_poll_options (poll_id, position, label)
SELECT l.poll_id, o.n - 1, o.label FROM thread_polls l JOIN posts p ON p.id = l.thread_id
CROSS JOIN unnest(CASE p.n WHEN 19 THEN ARRAY['Library 5th floor', 'Anggrek cafeteria', 'Empty classroom', 'Home (cope)']
    ELSE ARRAY['One is plenty', 'Two, manageable', 'Three, send help'] END) WITH ORDINALITY AS o (label, n);
INSERT INTO thread_poll_votes (poll_id, user_id, option_id)
SELECT l.poll_id, pg_temp.person(d.user_name), o.option_id FROM thread_polls l CROSS JOIN demo d
JOIN thread_poll_options o ON o.poll_id = l.poll_id AND o.position = (d.n * d.n) % 3;
UPDATE thread_poll_options o SET vote_count = (SELECT count(*) FROM thread_poll_votes v WHERE v.option_id = o.option_id);

-- A third of the people like each post, and every fourth post is saved by two.
INSERT INTO likes (user_id, thread_id, created_at)
SELECT pg_temp.person(d.user_name), p.id, t.created_at + d.n * interval '4 minutes'
FROM posts p JOIN threads t ON t.thread_id = p.id JOIN demo d ON (d.n + p.n) % 3 = 0;
INSERT INTO bookmarks (user_id, thread_id)
SELECT pg_temp.person(d.user_name), p.id FROM posts p JOIN demo d ON d.n IN (1 + p.n % 13, 1 + (p.n + 1) % 13) WHERE p.n % 4 = 1;
UPDATE threads t SET like_count = (SELECT count(*) FROM likes l WHERE l.thread_id = t.thread_id),
    bookmark_count = (SELECT count(*) FROM bookmarks b WHERE b.thread_id = t.thread_id),
    repost_count = (SELECT count(*) FROM threads r WHERE r.original_thread_id = t.thread_id AND r.type = 'REPOST')
FROM posts p WHERE p.id = t.thread_id;

-- Events of communities, and one for every campus.
CREATE TEMP TABLE meetings (club text, title text, place text, days integer, description text, comments text[]) ON COMMIT DROP;
INSERT INTO meetings VALUES
    ('BNCC', 'BNCC Web Dev Bootcamp, Day 1', 'Anggrek Campus, Lab 7', 4, 'Hands-on intro to modern web development. Bring your laptop. Snacks provided 🍕', ARRAY['devin.hi: Do we need to install anything beforehand?', 'Octa.hi: Just have Node and VS Code ready, we''ll cover the rest!']),
    ('Binus Basketball Club', 'Inter-Faculty Tournament, Round 1', 'Binus Sports Hall', 6, 'First round vs Faculty of Engineering. Come support the team! 🏀', ARRAY['eko.hi: Bringing the whole squad to cheer 📣']),
    ('Klik! Photography Club', 'Campus After Dark: Photo Walk', 'Meet at Anggrek lobby, 6PM', 9, 'Evening photo walk around Kemanggisan. Tripods recommended. Theme: long exposure 📷', ARRAY['dina.hi: finally an excuse to use my tripod']);
INSERT INTO community_events (community_id, created_by_user_id, title, description, location, start_time, end_time, comment_count)
SELECT c.community_id, c.user_id, m.title, m.description, m.place, now() + m.days * interval '1 day',
    now() + m.days * interval '1 day' + interval '3 hours', cardinality(m.comments)
FROM meetings m JOIN communities c ON c.name = m.club;
INSERT INTO community_event_invitees (community_event_id, user_id)
SELECT e.id, m.user_id FROM community_events e JOIN community_members m USING (community_id) WHERE m.role = 'MEMBER';
INSERT INTO community_event_comments (community_event_id, user_id, content, created_at)
SELECT e.id, pg_temp.person(split_part(a.line, ': ', 1)), substr(a.line, strpos(a.line, ': ') + 2), now() - interval '1 hour' + a.n * interval '5 minutes'
FROM meetings m JOIN community_events e USING (title) CROSS JOIN unnest(m.comments) WITH ORDINALITY AS a (line, n);
WITH event AS (
    INSERT INTO events (user_id, title, description, location, type, status, start_time, end_time, participant_count)
    VALUES (pg_temp.person('bella.hi'), 'Binus Tech & Arts Festival', 'A campus-wide celebration of student tech projects, art exhibitions, music, and food stalls. Open to all Binusians!',
        'Anggrek Campus Atrium', 'unofficial', 'approved', now() + interval '14 days', now() + interval '14 days 8 hours', 6)
    RETURNING id
), audience AS (
    INSERT INTO event_faculty_locations (event_id, faculty_location_id)
    SELECT event.id, l.id FROM event JOIN faculty_locations l ON l.is_all_regions
)
INSERT INTO event_participants (event_id, user_id)
SELECT event.id, pg_temp.person(who) FROM event, unnest(ARRAY['Octa.hi', 'devin.hi', 'hana.hi', 'gilang.hi', 'dina.hi', 'irfan.hi']) AS who;

-- What the admin pages show.
INSERT INTO feedbacks (user_id, type, status, body, created_at)
SELECT pg_temp.person(f.who), f.type, f.status, f.body, now() - f.n * interval '1 day' FROM (VALUES
    (1, 'aldi.hi', 'feature_request', 'planned', 'Would be great to switch to dark mode automatically at night.'),
    (2, 'bella.hi', 'bug', 'in_progress', 'When attaching 4 images the preview grid flickers for a second.'),
    (3, 'hana.hi', 'feature_request', 'open', 'Let me save a thread as a draft before posting.'),
    (4, 'eko.hi', 'bug', 'resolved', 'Badge stays after opening the notification page.'),
    (5, 'fira.hi', 'feature_request', 'rejected', 'Allow posting without showing my username.'),
    (6, 'gilang.hi', 'feature_request', 'open', 'A dedicated album tab for photography posts.')) AS f (n, who, type, status, body);
INSERT INTO reports (reporter_id, about, reported_user_id, reported_post_id, post_text, violation_id, explanation, status, closed_by, closed_at, created_at)
SELECT pg_temp.person(r.who), 'post', t.user_id, t.thread_id, t.content, v.id, r.words, r.status,
    CASE WHEN r.status <> 'pending' THEN pg_temp.person('Octa.hi') END, CASE WHEN r.status <> 'pending' THEN now() END, now() - r.n * interval '9 hours'
FROM (VALUES
    (1, 'chermiese', 4, 'Spam', 'pending', 'Posts the same promo link every hour.'),
    (2, 'dina.hi', 12, 'Misinformation', 'pending', 'Claims the exam schedule was moved, which is not true.'),
    (3, 'caesar.hi', 14, 'Harassment', 'pending', 'Keeps mocking my replies under every thread.'),
    (4, 'fira.hi', 9, 'Spam', 'resolved', 'Mass-tagging users in unrelated threads.'),
    (5, 'hana.hi', 5, 'Other', 'rejected', 'I just disagree with this opinion.'),
    (6, 'jihan.hi', 10, 'Copyright Infringement', 'pending', 'Reposted a paid course material without credit.')) AS r (n, who, post, violation, status, words)
JOIN posts p ON p.n = r.post JOIN threads t ON t.thread_id = p.id JOIN violations v ON v.name = r.violation;

-- Activity shows only what really happened, so the notices come from the likes, replies and follows.
INSERT INTO notifications (type, sender_user_id, recipient_user_id, reference_id, created_at)
SELECT DISTINCT ON (t.thread_id) 'like', l.user_id, t.user_id, t.thread_id, l.created_at
FROM likes l JOIN threads t USING (thread_id) WHERE l.user_id <> t.user_id ORDER BY t.thread_id, l.created_at DESC;
INSERT INTO notifications (type, sender_user_id, recipient_user_id, reference_id, created_at)
SELECT 'comment', r.user_id, t.user_id, r.thread_id, r.created_at
FROM threads r JOIN threads t ON t.thread_id = r.parent_id WHERE r.user_id <> t.user_id;
INSERT INTO notifications (type, sender_user_id, recipient_user_id, reference_id, created_at)
SELECT 'follow', follower_id, following_id, following_id, created_at FROM follows;
