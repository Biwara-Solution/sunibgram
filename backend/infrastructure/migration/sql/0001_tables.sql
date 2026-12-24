-- Every table the app starts with. Later changes go in a new numbered file; never edit this one.

CREATE EXTENSION IF NOT EXISTS pg_trgm;

CREATE TABLE roles (
    role_id bigserial PRIMARY KEY,
    name text NOT NULL,
    created_at timestamptz,
    updated_at timestamptz
);
CREATE UNIQUE INDEX idx_roles_name ON roles (name);

CREATE TABLE users (
    user_id bigserial PRIMARY KEY,
    name text NOT NULL,
    user_name text NOT NULL,
    email text NOT NULL,
    password text NOT NULL,
    role_id bigint NOT NULL DEFAULT 1 REFERENCES roles(role_id) ON DELETE RESTRICT,
    onboarding_completed boolean NOT NULL DEFAULT false,
    terms_accepted boolean NOT NULL DEFAULT false,
    created_at timestamptz,
    updated_at timestamptz
);
CREATE UNIQUE INDEX idx_users_email ON users (email);
CREATE UNIQUE INDEX idx_users_user_name ON users (user_name);
CREATE INDEX idx_users_name_search ON users USING gin (name gin_trgm_ops, user_name gin_trgm_ops);

CREATE TABLE bookmark_collections (
    id bigserial PRIMARY KEY,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    name varchar(50) NOT NULL,
    description text,
    item_count bigint NOT NULL DEFAULT 0,
    created_at timestamptz,
    updated_at timestamptz
);
CREATE UNIQUE INDEX idx_bookmark_collections_user_name ON bookmark_collections (user_id, name);

CREATE TABLE categories (
    id uuid PRIMARY KEY,
    name varchar(100) NOT NULL,
    created_at timestamptz
);
CREATE UNIQUE INDEX idx_categories_name ON categories (name);

CREATE TABLE communities (
    community_id bigserial PRIMARY KEY,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    name varchar(100) NOT NULL,
    description text,
    category_id uuid REFERENCES categories(id) ON DELETE SET NULL,
    visibility varchar(10) NOT NULL DEFAULT 'PUBLIC',
    banner_object_name varchar(500),
    member_count bigint NOT NULL DEFAULT 1,
    created_at timestamptz,
    updated_at timestamptz
);
CREATE INDEX idx_communities_category_id ON communities (category_id);
CREATE INDEX idx_communities_visibility ON communities (visibility);
CREATE INDEX idx_community_creator ON communities (user_id, created_at DESC);

CREATE TABLE threads (
    thread_id bigserial PRIMARY KEY,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    community_id bigint REFERENCES communities(community_id) ON DELETE CASCADE,
    type varchar(10) NOT NULL DEFAULT 'POST',
    content text NOT NULL,
    reply_permission varchar(16) NOT NULL DEFAULT 'EVERYONE',
    -- No link on these three: a reply or quote stays when the post it points to is deleted.
    parent_id bigint,
    root_id bigint,
    original_thread_id bigint,
    like_count bigint NOT NULL DEFAULT 0,
    repost_count bigint NOT NULL DEFAULT 0,
    bookmark_count bigint NOT NULL DEFAULT 0,
    comment_count bigint NOT NULL DEFAULT 0,
    share_count bigint NOT NULL DEFAULT 0,
    feed_score double precision NOT NULL DEFAULT 0,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz
);
CREATE INDEX idx_threads_recent ON threads (created_at DESC, thread_id DESC);
CREATE INDEX idx_threads_user_recent ON threads (user_id, created_at DESC, thread_id DESC);
CREATE INDEX idx_threads_community_recent ON threads (community_id, created_at DESC, thread_id DESC) WHERE community_id IS NOT NULL;
CREATE INDEX idx_threads_score ON threads (feed_score DESC, created_at DESC) WHERE feed_score > 0;
CREATE INDEX idx_threads_parent ON threads (parent_id, created_at) WHERE parent_id IS NOT NULL;
CREATE INDEX idx_threads_root ON threads (root_id) WHERE root_id IS NOT NULL;
CREATE INDEX idx_threads_original ON threads (original_thread_id) WHERE original_thread_id IS NOT NULL;
CREATE UNIQUE INDEX uq_threads_one_repost ON threads (user_id, original_thread_id) WHERE type = 'REPOST';
CREATE INDEX idx_threads_content_search ON threads USING gin (content gin_trgm_ops) WHERE type <> 'REPOST';

CREATE TABLE bookmark_collection_items (
    collection_id bigint NOT NULL REFERENCES bookmark_collections(id) ON DELETE CASCADE,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    thread_id bigint NOT NULL REFERENCES threads(thread_id) ON DELETE CASCADE,
    created_at timestamptz,
    PRIMARY KEY (collection_id, user_id, thread_id)
);
CREATE INDEX idx_bci_user_thread ON bookmark_collection_items (user_id, thread_id);
CREATE INDEX idx_bci_thread ON bookmark_collection_items (thread_id);

CREATE TABLE bookmarks (
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    thread_id bigint NOT NULL REFERENCES threads(thread_id) ON DELETE CASCADE,
    created_at timestamptz,
    PRIMARY KEY (user_id, thread_id)
);
CREATE INDEX idx_bookmarks_user_created ON bookmarks (user_id, created_at DESC);
CREATE INDEX idx_bookmarks_thread ON bookmarks (thread_id);

CREATE TABLE chat_rooms (
    room_id bigserial PRIMARY KEY,
    name varchar(100),
    description text,
    avatar_url varchar(500),
    type varchar(10) NOT NULL,
    member_count bigint NOT NULL DEFAULT 0,
    encrypted_key text,
    created_at timestamptz,
    updated_at timestamptz
);

CREATE TABLE chats (
    chat_id bigserial PRIMARY KEY,
    room_id bigint NOT NULL REFERENCES chat_rooms(room_id) ON DELETE CASCADE,
    sender_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    reply_to_id bigint REFERENCES chats(chat_id) ON DELETE SET NULL,
    message text,
    gif_url text,
    shared_thread_id bigint REFERENCES threads(thread_id) ON DELETE SET NULL,
    is_read boolean NOT NULL DEFAULT false,
    is_edited boolean NOT NULL DEFAULT false,
    edited_at timestamptz,
    deleted_at timestamptz,
    created_at timestamptz
);
CREATE INDEX idx_chats_reply_to_id ON chats (reply_to_id);
CREATE INDEX idx_chats_shared_thread_id ON chats (shared_thread_id);
CREATE INDEX idx_chats_room_recent ON chats (room_id, chat_id DESC) WHERE deleted_at IS NULL;

CREATE TABLE chat_media (
    media_id bigserial PRIMARY KEY,
    chat_id bigint NOT NULL REFERENCES chats(chat_id) ON DELETE CASCADE,
    object_name text NOT NULL,
    media_type varchar(50) NOT NULL,
    file_size bigint,
    created_at timestamptz
);
CREATE INDEX idx_chat_media_chat_id ON chat_media (chat_id);

CREATE TABLE chat_reactions (
    reaction_id bigserial PRIMARY KEY,
    chat_id bigint NOT NULL REFERENCES chats(chat_id) ON DELETE CASCADE,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    emoji varchar(32) NOT NULL,
    created_at timestamptz
);
CREATE UNIQUE INDEX idx_chat_reaction_unique ON chat_reactions (chat_id, user_id, emoji);

CREATE TABLE chat_reads (
    read_id bigserial PRIMARY KEY,
    chat_id bigint NOT NULL REFERENCES chats(chat_id) ON DELETE CASCADE,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    read_at timestamptz
);
CREATE UNIQUE INDEX idx_chat_reads_chat_user ON chat_reads (chat_id, user_id);
CREATE INDEX idx_chat_reads_user_id ON chat_reads (user_id);

CREATE TABLE chat_room_members (
    room_id bigint NOT NULL REFERENCES chat_rooms(room_id) ON DELETE CASCADE,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    joined_at timestamptz,
    is_muted boolean NOT NULL DEFAULT false,
    PRIMARY KEY (room_id, user_id)
);
CREATE INDEX idx_chat_room_members_user ON chat_room_members (user_id, room_id);

CREATE TABLE community_action_confirmations (
    id bigserial PRIMARY KEY,
    community_id bigint NOT NULL,
    actor_user_id bigint NOT NULL,
    target_user_id bigint,
    type varchar(32) NOT NULL,
    community_name varchar(120),
    created_at timestamptz
);
CREATE INDEX idx_community_action_confirmations_actor_user_id ON community_action_confirmations (actor_user_id);
CREATE INDEX idx_community_action_confirmations_community_id ON community_action_confirmations (community_id);
CREATE INDEX idx_community_action_confirmations_target_user_id ON community_action_confirmations (target_user_id);
CREATE INDEX idx_community_action_confirmations_type ON community_action_confirmations (type);

CREATE TABLE community_events (
    id bigserial PRIMARY KEY,
    community_id bigint NOT NULL REFERENCES communities(community_id) ON DELETE CASCADE,
    created_by_user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    title varchar(255) NOT NULL,
    description text,
    location varchar(255),
    start_time timestamptz NOT NULL,
    end_time timestamptz NOT NULL,
    banner_object_name varchar(500),
    pinned_comment_id bigint,
    comment_count bigint NOT NULL DEFAULT 0,
    created_at timestamptz,
    updated_at timestamptz
);
CREATE INDEX idx_community_events_community_start ON community_events (community_id, start_time DESC);
CREATE INDEX idx_community_events_created_by_user_id ON community_events (created_by_user_id);
CREATE INDEX idx_community_events_end_time ON community_events (end_time);
CREATE INDEX idx_community_events_pinned_comment_id ON community_events (pinned_comment_id);
CREATE INDEX idx_community_events_start_time ON community_events (start_time);

CREATE TABLE community_event_comments (
    id bigserial PRIMARY KEY,
    community_event_id bigint NOT NULL REFERENCES community_events(id) ON DELETE CASCADE,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    content text NOT NULL,
    created_at timestamptz,
    updated_at timestamptz
);
CREATE INDEX idx_community_event_comments_event_created ON community_event_comments (community_event_id, created_at);
CREATE INDEX idx_community_event_comments_user_id ON community_event_comments (user_id);

CREATE TABLE community_event_invitees (
    community_event_id bigint NOT NULL REFERENCES community_events(id) ON DELETE CASCADE,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    created_at timestamptz,
    PRIMARY KEY (community_event_id, user_id)
);
CREATE INDEX idx_community_event_invitees_user ON community_event_invitees (user_id);

CREATE TABLE community_event_reactions (
    community_event_id bigint NOT NULL REFERENCES community_events(id) ON DELETE CASCADE,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    emoji varchar(32) NOT NULL,
    created_at timestamptz,
    PRIMARY KEY (community_event_id, user_id)
);

CREATE TABLE community_members (
    community_id bigint NOT NULL REFERENCES communities(community_id) ON DELETE CASCADE,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    role varchar(12) NOT NULL DEFAULT 'MEMBER',
    joined_at timestamptz,
    PRIMARY KEY (community_id, user_id)
);
CREATE INDEX idx_community_members_user_community ON community_members (user_id, community_id);

CREATE TABLE community_requests (
    community_id bigint NOT NULL REFERENCES communities(community_id) ON DELETE CASCADE,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    status varchar(10) NOT NULL DEFAULT 'PENDING',
    created_at timestamptz,
    updated_at timestamptz,
    PRIMARY KEY (community_id, user_id)
);

CREATE TABLE community_rules (
    id bigserial PRIMARY KEY,
    community_id bigint NOT NULL REFERENCES communities(community_id) ON DELETE CASCADE,
    order_num bigint NOT NULL,
    text varchar(500) NOT NULL,
    created_at timestamptz,
    updated_at timestamptz
);
CREATE UNIQUE INDEX idx_community_rule_order ON community_rules (community_id, order_num);

CREATE TABLE community_thread_pins (
    community_id bigint NOT NULL REFERENCES communities(community_id) ON DELETE CASCADE,
    thread_id bigint NOT NULL REFERENCES threads(thread_id) ON DELETE CASCADE,
    created_at timestamptz,
    PRIMARY KEY (community_id, thread_id)
);

CREATE TABLE event_action_confirmations (
    id bigserial PRIMARY KEY,
    event_id varchar(64) NOT NULL,
    actor_user_id bigint NOT NULL,
    type varchar(32) NOT NULL,
    event_title varchar(200),
    created_at timestamptz
);
CREATE INDEX idx_event_action_confirmations_actor_user_id ON event_action_confirmations (actor_user_id);
CREATE INDEX idx_event_action_confirmations_event_id ON event_action_confirmations (event_id);
CREATE INDEX idx_event_action_confirmations_type ON event_action_confirmations (type);

CREATE TABLE events (
    id varchar(36) PRIMARY KEY,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    title varchar(255) NOT NULL,
    description text,
    location varchar(255),
    type varchar(20) NOT NULL DEFAULT 'unofficial',
    status varchar(20) NOT NULL DEFAULT 'pending',
    start_time timestamptz NOT NULL,
    end_time timestamptz NOT NULL,
    banner_object_name varchar(500),
    attachment_object_name varchar(500),
    docs jsonb DEFAULT '[]',
    participant_count bigint NOT NULL DEFAULT 0,
    thread_count bigint NOT NULL DEFAULT 0,
    like_count bigint NOT NULL DEFAULT 0,
    repost_count bigint NOT NULL DEFAULT 0,
    share_count bigint NOT NULL DEFAULT 0,
    week_thread_count bigint DEFAULT 0,
    week_like_count bigint DEFAULT 0,
    week_repost_count bigint DEFAULT 0,
    week_share_count bigint DEFAULT 0,
    created_at timestamptz,
    updated_at timestamptz
);
CREATE INDEX idx_events_end_time ON events (end_time);
CREATE INDEX idx_events_start_time ON events (start_time);
CREATE INDEX idx_events_status ON events (status);
CREATE INDEX idx_events_user_id ON events (user_id);

CREATE TABLE faculty_locations (
    id bigserial PRIMARY KEY,
    name varchar(150) NOT NULL,
    address varchar(500) DEFAULT '',
    region varchar(100) NOT NULL,
    is_all_regions boolean NOT NULL DEFAULT false,
    sort_order bigint NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX idx_faculty_locations_name ON faculty_locations (name);
CREATE INDEX idx_faculty_locations_region ON faculty_locations (region);

CREATE TABLE event_faculty_locations (
    event_id varchar(36) NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    faculty_location_id bigint NOT NULL REFERENCES faculty_locations(id) ON DELETE CASCADE,
    PRIMARY KEY (event_id, faculty_location_id)
);
CREATE INDEX idx_event_faculty_locations_faculty_location_id ON event_faculty_locations (faculty_location_id);

CREATE TABLE event_participants (
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    event_id varchar(36) NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    joined_at timestamptz,
    PRIMARY KEY (user_id, event_id)
);
CREATE INDEX idx_event_participants_user_joined ON event_participants (user_id, joined_at DESC);

CREATE TABLE event_reviews (
    id uuid PRIMARY KEY,
    event_id varchar(36) NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    admin_id bigint NOT NULL REFERENCES users(user_id),
    action varchar(20) NOT NULL,
    note text,
    created_at timestamptz
);
CREATE INDEX idx_event_reviews_admin_id ON event_reviews (admin_id);
CREATE INDEX idx_event_reviews_event_id ON event_reviews (event_id);

CREATE TABLE event_thread_pins (
    event_id varchar(36) NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    thread_id bigint NOT NULL REFERENCES threads(thread_id) ON DELETE CASCADE,
    created_at timestamptz,
    PRIMARY KEY (event_id, thread_id)
);

CREATE TABLE faculties (
    faculty_id bigserial PRIMARY KEY,
    faculty_name varchar(100) NOT NULL,
    total_users bigint NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX idx_faculties_faculty_name ON faculties (faculty_name);

CREATE TABLE feedbacks (
    id uuid PRIMARY KEY,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    type varchar(20) NOT NULL,
    title varchar(200) NOT NULL,
    body text NOT NULL,
    status varchar(20) NOT NULL DEFAULT 'open',
    created_at timestamptz,
    updated_at timestamptz
);
CREATE INDEX idx_feedbacks_status ON feedbacks (status);
CREATE INDEX idx_feedbacks_type ON feedbacks (type);
CREATE INDEX idx_feedbacks_user_id ON feedbacks (user_id);

CREATE TABLE feedback_media (
    media_id bigserial PRIMARY KEY,
    feedback_id uuid NOT NULL REFERENCES feedbacks(id) ON DELETE CASCADE,
    object_name text NOT NULL,
    created_at timestamptz
);
CREATE INDEX idx_feedback_media_feedback_id ON feedback_media (feedback_id);

CREATE TABLE feedback_votes (
    feedback_id uuid NOT NULL REFERENCES feedbacks(id) ON DELETE CASCADE,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    value smallint NOT NULL,
    created_at timestamptz,
    updated_at timestamptz,
    PRIMARY KEY (feedback_id, user_id)
);

CREATE TABLE hashtags (
    id uuid PRIMARY KEY,
    name varchar(255) NOT NULL,
    thread_count bigint NOT NULL DEFAULT 0,
    like_count bigint NOT NULL DEFAULT 0,
    repost_count bigint NOT NULL DEFAULT 0,
    share_count bigint NOT NULL DEFAULT 0,
    week_thread_count bigint NOT NULL DEFAULT 0,
    week_like_count bigint NOT NULL DEFAULT 0,
    week_repost_count bigint NOT NULL DEFAULT 0,
    week_share_count bigint NOT NULL DEFAULT 0,
    created_at timestamptz
);
CREATE UNIQUE INDEX idx_hashtags_name ON hashtags (name);

CREATE TABLE likes (
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    thread_id bigint NOT NULL REFERENCES threads(thread_id) ON DELETE CASCADE,
    created_at timestamptz,
    PRIMARY KEY (user_id, thread_id)
);
CREATE INDEX idx_likes_user_created ON likes (user_id, created_at DESC);
CREATE INDEX idx_likes_thread ON likes (thread_id);

CREATE TABLE notification_user_mutes (
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    muted_user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    created_at timestamptz,
    PRIMARY KEY (user_id, muted_user_id)
);
CREATE INDEX idx_notification_user_mute_muted ON notification_user_mutes (muted_user_id);

CREATE TABLE notifications (
    id bigserial PRIMARY KEY,
    type varchar(50) NOT NULL,
    message text NOT NULL,
    sender_user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    recipient_user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    reference_id bigint,
    created_at timestamptz
);
CREATE INDEX idx_notifications_recipient_created ON notifications (recipient_user_id, created_at DESC);

CREATE TABLE profile_field_changes (
    id bigserial PRIMARY KEY,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    field varchar(20) NOT NULL,
    changed_at timestamptz NOT NULL,
    old_value varchar(50) DEFAULT '',
    new_value varchar(50) DEFAULT ''
);
CREATE INDEX idx_pfc_user_field ON profile_field_changes (user_id, field);

CREATE TABLE violations (
    id uuid PRIMARY KEY,
    name varchar(100) NOT NULL,
    description text NOT NULL,
    created_at timestamptz,
    updated_at timestamptz
);
CREATE UNIQUE INDEX idx_violations_name ON violations (name);

CREATE TABLE reports (
    id uuid PRIMARY KEY,
    reporter_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    reported_user_id bigint REFERENCES users(user_id) ON DELETE SET NULL,
    reported_post_id bigint REFERENCES threads(thread_id) ON DELETE SET NULL,
    violation_id uuid NOT NULL REFERENCES violations(id) ON DELETE RESTRICT,
    explanation text NOT NULL,
    status varchar(20) NOT NULL DEFAULT 'pending',
    created_at timestamptz,
    updated_at timestamptz
);
CREATE INDEX idx_reports_reported_post_id ON reports (reported_post_id);
CREATE INDEX idx_reports_reported_user_id ON reports (reported_user_id);
CREATE INDEX idx_reports_reporter_id ON reports (reporter_id);
CREATE INDEX idx_reports_status ON reports (status);
CREATE INDEX idx_reports_violation_id ON reports (violation_id);

CREATE TABLE thread_events (
    thread_id bigint NOT NULL REFERENCES threads(thread_id) ON DELETE CASCADE,
    event_id varchar(36) NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    is_official boolean NOT NULL DEFAULT false,
    created_at timestamptz,
    PRIMARY KEY (thread_id, event_id)
);
CREATE INDEX idx_thread_events_event ON thread_events (event_id, thread_id);

CREATE TABLE thread_hashtags (
    thread_id bigint NOT NULL REFERENCES threads(thread_id) ON DELETE CASCADE,
    hashtag_id uuid NOT NULL REFERENCES hashtags(id) ON DELETE CASCADE,
    created_at timestamptz,
    PRIMARY KEY (thread_id, hashtag_id)
);
CREATE INDEX idx_thread_hashtags_hashtag_id ON thread_hashtags (hashtag_id);

CREATE TABLE thread_media (
    media_id bigserial PRIMARY KEY,
    thread_id bigint NOT NULL REFERENCES threads(thread_id) ON DELETE CASCADE,
    object_name text NOT NULL,
    created_at timestamptz
);
CREATE INDEX idx_thread_media_thread_id ON thread_media (thread_id);

CREATE TABLE thread_pins (
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    thread_id bigint NOT NULL REFERENCES threads(thread_id) ON DELETE CASCADE,
    created_at timestamptz,
    PRIMARY KEY (user_id, thread_id)
);
CREATE INDEX idx_thread_pins_thread ON thread_pins (thread_id);

CREATE TABLE thread_polls (
    poll_id bigserial PRIMARY KEY,
    thread_id bigint NOT NULL REFERENCES threads(thread_id) ON DELETE CASCADE,
    question text,
    ends_at timestamptz NOT NULL,
    total_votes bigint NOT NULL DEFAULT 0,
    created_at timestamptz,
    updated_at timestamptz
);
CREATE INDEX idx_thread_polls_ends_at ON thread_polls (ends_at);
CREATE UNIQUE INDEX idx_thread_polls_thread_id ON thread_polls (thread_id);

CREATE TABLE thread_poll_options (
    option_id bigserial PRIMARY KEY,
    poll_id bigint NOT NULL REFERENCES thread_polls(poll_id) ON DELETE CASCADE,
    label varchar(25) NOT NULL,
    object_name varchar(500),
    "position" smallint NOT NULL,
    vote_count bigint NOT NULL DEFAULT 0,
    created_at timestamptz
);
CREATE INDEX idx_thread_poll_options_poll_id ON thread_poll_options (poll_id);

CREATE TABLE thread_poll_votes (
    vote_id bigserial PRIMARY KEY,
    poll_id bigint NOT NULL REFERENCES thread_polls(poll_id) ON DELETE CASCADE,
    option_id bigint NOT NULL REFERENCES thread_poll_options(option_id) ON DELETE CASCADE,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    created_at timestamptz
);
CREATE INDEX idx_thread_poll_votes_option_id ON thread_poll_votes (option_id);
CREATE INDEX idx_thread_poll_votes_user_id ON thread_poll_votes (user_id);
CREATE UNIQUE INDEX uq_poll_user ON thread_poll_votes (poll_id, user_id);

CREATE TABLE trend_report_reasons (
    id uuid PRIMARY KEY,
    code varchar(50) NOT NULL,
    label varchar(120) NOT NULL,
    created_at timestamptz,
    updated_at timestamptz
);
CREATE UNIQUE INDEX idx_trend_report_reasons_code ON trend_report_reasons (code);

CREATE TABLE trend_reports (
    id uuid PRIMARY KEY,
    reporter_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    hashtag_id uuid NOT NULL REFERENCES hashtags(id) ON DELETE CASCADE,
    reason_id uuid NOT NULL REFERENCES trend_report_reasons(id) ON DELETE RESTRICT,
    created_at timestamptz
);
CREATE INDEX idx_trend_reports_hashtag_id ON trend_reports (hashtag_id);
CREATE INDEX idx_trend_reports_reason_id ON trend_reports (reason_id);
CREATE UNIQUE INDEX uniq_trend_report_user_hashtag ON trend_reports (reporter_id, hashtag_id);

CREATE TABLE trending_user_snapshots (
    snapshot_id bigserial PRIMARY KEY,
    week_start_date date NOT NULL,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    rank bigint NOT NULL,
    score numeric NOT NULL,
    likes_in bigint NOT NULL DEFAULT 0,
    comments_in bigint NOT NULL DEFAULT 0,
    bookmarks_in bigint NOT NULL DEFAULT 0,
    reposts_in bigint NOT NULL DEFAULT 0,
    thread_count bigint NOT NULL DEFAULT 0,
    likes_out bigint NOT NULL DEFAULT 0,
    comments_out bigint NOT NULL DEFAULT 0,
    bookmarks_out bigint NOT NULL DEFAULT 0,
    posts_out bigint NOT NULL DEFAULT 0,
    snapshot_at timestamptz NOT NULL
);
CREATE INDEX idx_snapshot_user_week ON trending_user_snapshots (user_id);
CREATE UNIQUE INDEX idx_snapshot_week_user ON trending_user_snapshots (week_start_date, user_id);

CREATE TABLE user_blocks (
    blocker_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    blocked_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    created_at timestamptz,
    PRIMARY KEY (blocker_id, blocked_id)
);
CREATE INDEX idx_user_block_blocked ON user_blocks (blocked_id);

CREATE TABLE user_community_pins (
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    community_id bigint NOT NULL REFERENCES communities(community_id) ON DELETE CASCADE,
    created_at timestamptz,
    PRIMARY KEY (user_id, community_id)
);
CREATE INDEX idx_user_community_pins_user_created ON user_community_pins (user_id, created_at DESC);

CREATE TABLE user_event_pins (
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    event_id varchar(36) NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    created_at timestamptz,
    PRIMARY KEY (user_id, event_id)
);
CREATE INDEX idx_user_event_pins_user_created ON user_event_pins (user_id, created_at DESC);

CREATE TABLE user_faculties (
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    faculty_id bigint NOT NULL REFERENCES faculties(faculty_id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, faculty_id)
);
CREATE INDEX idx_user_faculties_faculty ON user_faculties (faculty_id, user_id);

CREATE TABLE user_profiles (
    profile_id bigserial PRIMARY KEY,
    user_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    gender varchar(30),
    birthday_date date,
    avatar_object_name text DEFAULT '',
    banner_object_name text DEFAULT '',
    bio text DEFAULT '',
    faculty_location_id bigint REFERENCES faculty_locations(id) ON DELETE SET NULL,
    created_at timestamptz,
    updated_at timestamptz,
    CONSTRAINT chk_user_profiles_gender CHECK (gender IN ('male', 'female', 'other', 'prefer_not_to_say'))
);
CREATE INDEX idx_user_profiles_faculty_location ON user_profiles (faculty_location_id) WHERE (faculty_location_id IS NOT NULL);
CREATE UNIQUE INDEX idx_user_profiles_user_id ON user_profiles (user_id);

CREATE TABLE user_relationships (
    follower_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    following_id bigint NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    created_at timestamptz,
    PRIMARY KEY (follower_id, following_id)
);
CREATE INDEX idx_user_rel_follower_created ON user_relationships (follower_id, created_at DESC);
CREATE INDEX idx_user_rel_following_created ON user_relationships (following_id, created_at DESC);

CREATE TABLE user_settings (
    user_id bigint PRIMARY KEY REFERENCES users(user_id) ON DELETE CASCADE,
    is_private boolean NOT NULL DEFAULT false,
    user_theme varchar(20) NOT NULL DEFAULT 'black',
    CONSTRAINT chk_user_settings_theme CHECK (user_theme IN ('black', 'white'))
);

CREATE TABLE user_stats (
    user_id bigint PRIMARY KEY REFERENCES users(user_id) ON DELETE CASCADE,
    follower_count bigint NOT NULL DEFAULT 0,
    following_count bigint NOT NULL DEFAULT 0
);

CREATE TABLE verification_codes (
    id bigserial PRIMARY KEY,
    email text NOT NULL,
    code text NOT NULL,
    type varchar(32) NOT NULL,
    expires_at timestamptz NOT NULL,
    used boolean NOT NULL DEFAULT false,
    created_at timestamptz
);
CREATE INDEX idx_verification_codes_email ON verification_codes (email);
CREATE INDEX idx_verification_codes_expires_at ON verification_codes (expires_at);

