-- A report keeps what it was about, so it still makes sense after an admin removed the post.
-- reported_user_id is the person it is about: the reported account, or the author of the post.
ALTER TABLE reports
    ADD COLUMN about varchar(10) NOT NULL DEFAULT 'person' CHECK (about IN ('person', 'post', 'reply')),
    ADD COLUMN post_text text NOT NULL DEFAULT '',
    ADD COLUMN closed_by bigint REFERENCES users(user_id) ON DELETE SET NULL,
    ADD COLUMN closed_at timestamptz;
UPDATE reports r SET about = CASE WHEN t.parent_id IS NULL THEN 'post' ELSE 'reply' END,
    post_text = t.content, reported_user_id = t.user_id
FROM threads t WHERE t.thread_id = r.reported_post_id;
UPDATE reports SET about = 'post' WHERE reported_user_id IS NULL;
UPDATE reports SET status = 'resolved' WHERE status = 'reviewed';

-- The notice to an author whose post was removed. The post is gone, so it points at the report.
ALTER TABLE notifications ADD COLUMN report_id uuid REFERENCES reports(id) ON DELETE CASCADE;
ALTER TABLE notifications DROP CONSTRAINT chk_notifications_about;
ALTER TABLE notifications ADD CONSTRAINT chk_notifications_about CHECK (num_nonnulls(reference_id, event_id, report_id) = 1);
CREATE INDEX idx_notifications_report ON notifications (report_id) WHERE report_id IS NOT NULL;

-- The Database page of the admin shows these. Give every new table one.
COMMENT ON TABLE bookmark_collection_items IS 'Which saved posts are in which collection.';
COMMENT ON TABLE bookmark_collections IS 'Collections that students made for saved posts.';
COMMENT ON TABLE bookmarks IS 'Saved posts.';
COMMENT ON TABLE categories IS 'Categories that sort communities.';
COMMENT ON TABLE chat_media IS 'Photos, videos and voice notes in messages.';
COMMENT ON TABLE chat_reactions IS 'Reactions to messages.';
COMMENT ON TABLE chat_room_members IS 'Who is in which chat, and how far they read.';
COMMENT ON TABLE chat_rooms IS 'Chats between two people and groups.';
COMMENT ON TABLE chats IS 'Messages. The text is encrypted.';
COMMENT ON TABLE communities IS 'Communities, with their name, category and who can see them.';
COMMENT ON TABLE community_action_confirmations IS 'Who deleted a community.';
COMMENT ON TABLE community_event_comments IS 'Comments on events of a community.';
COMMENT ON TABLE community_event_invitees IS 'People invited to an event of a community.';
COMMENT ON TABLE community_event_reactions IS 'Reactions to events of a community.';
COMMENT ON TABLE community_events IS 'Events inside one community.';
COMMENT ON TABLE community_members IS 'Who is in which community, and who is an admin there.';
COMMENT ON TABLE community_requests IS 'Requests to join a private community.';
COMMENT ON TABLE community_rules IS 'Rules of a community, in order.';
COMMENT ON TABLE community_thread_pins IS 'Posts pinned in a community.';
COMMENT ON TABLE event_action_confirmations IS 'Who deleted an event.';
COMMENT ON TABLE event_faculty_locations IS 'Campuses an event is for.';
COMMENT ON TABLE event_participants IS 'Who is going to which event.';
COMMENT ON TABLE event_reviews IS 'What an admin answered to an organiser.';
COMMENT ON TABLE event_thread_pins IS 'Posts pinned in an event.';
COMMENT ON TABLE events IS 'Campus events and the state of their review.';
COMMENT ON TABLE faculties IS 'Faculties, with the number of students.';
COMMENT ON TABLE faculty_locations IS 'Campuses.';
COMMENT ON TABLE feedback_media IS 'Pictures sent with feedback.';
COMMENT ON TABLE feedbacks IS 'Bugs and requests from students.';
COMMENT ON TABLE follow_requests IS 'Requests to follow a private account.';
COMMENT ON TABLE hashtags IS 'Every hashtag that was used.';
COMMENT ON TABLE job_runs IS 'When each timed job last ran.';
COMMENT ON TABLE likes IS 'Who liked which post.';
COMMENT ON TABLE notification_user_mutes IS 'Muted people.';
COMMENT ON TABLE notifications IS 'What happened, for the Activity page.';
COMMENT ON TABLE post_hidden IS 'Posts marked Not interested.';
COMMENT ON TABLE post_seen IS 'Which posts a student saw. Deleted after 30 days.';
COMMENT ON TABLE profile_field_changes IS 'When a name, username or campus was changed.';
COMMENT ON TABLE reports IS 'Reports about posts and people, and who closed them.';
COMMENT ON TABLE roles IS 'Names of the roles.';
COMMENT ON TABLE schema_migrations IS 'Which changes of the database already ran.';
COMMENT ON TABLE thread_events IS 'Which post belongs to which event.';
COMMENT ON TABLE thread_hashtags IS 'Which post has which hashtag.';
COMMENT ON TABLE thread_media IS 'Photos and videos of posts.';
COMMENT ON TABLE thread_pins IS 'Posts pinned to a profile.';
COMMENT ON TABLE thread_poll_options IS 'Choices of a poll.';
COMMENT ON TABLE thread_poll_votes IS 'Who voted for what.';
COMMENT ON TABLE thread_polls IS 'Polls and when they end.';
COMMENT ON TABLE threads IS 'Posts, replies and reposts.';
COMMENT ON TABLE trend_report_reasons IS 'Reasons to report a topic. Not used now.';
COMMENT ON TABLE trend_reports IS 'Reported topics. Not used now.';
COMMENT ON TABLE trending_user_snapshots IS 'Weekly places on the leaderboard, which is hidden now.';
COMMENT ON TABLE user_blocks IS 'Blocked people.';
COMMENT ON TABLE user_community_pins IS 'Communities a student keeps on top of their list.';
COMMENT ON TABLE user_faculties IS 'The faculty of each student.';
COMMENT ON TABLE user_profiles IS 'Photo, bio, birthday, gender and campus.';
COMMENT ON TABLE user_relationships IS 'Who follows whom.';
COMMENT ON TABLE user_settings IS 'Private account, theme and what shows in Activity.';
COMMENT ON TABLE user_stats IS 'Number of followers and following.';
COMMENT ON TABLE users IS 'Accounts, with name, email and role.';
COMMENT ON TABLE verification_codes IS 'Codes sent by email.';
COMMENT ON TABLE violations IS 'The choices a student gets after pressing Report.';

-- Deleting a category or faculty that is in use took it away from its communities and students.
ALTER TABLE communities DROP CONSTRAINT communities_category_id_fkey,
    ADD CONSTRAINT communities_category_id_fkey FOREIGN KEY (category_id) REFERENCES categories(id) ON DELETE RESTRICT;
ALTER TABLE user_faculties DROP CONSTRAINT user_faculties_faculty_id_fkey,
    ADD CONSTRAINT user_faculties_faculty_id_fkey FOREIGN KEY (faculty_id) REFERENCES faculties(faculty_id) ON DELETE RESTRICT;
