//! `sunibgram export <email>`: the copy of someone's data that the Privacy page promises.

use crate::{
    app::App,
    features::{messages, people::person::user_not_found},
    platform::error::Result,
};
use serde_json::{Map, Value};
use sqlx::AssertSqlSafe;

/// The name in the file and what it holds. $1 is the person. Never the password or the number of a session.
pub const PARTS: &[(&str, &str)] = &[
    (
        "account",
        "SELECT u.user_id, u.name, u.user_name, u.email, f.faculty_name, l.name AS campus, p.gender, p.birthday_date,
            p.bio, u.is_private, u.follower_count, u.following_count, u.created_at, u.closed_at, u.closed_reason,
            s.user_theme, s.like_notices, s.archive_after_days, s.feed_order
        FROM users u JOIN user_profiles p USING (user_id) JOIN user_settings s USING (user_id)
        LEFT JOIN faculties f USING (faculty_id) LEFT JOIN faculty_locations l ON l.id = p.faculty_location_id
        WHERE u.user_id = $1",
    ),
    (
        "changes_of_profile",
        "SELECT field, old_value, new_value, changed_at FROM profile_field_changes WHERE user_id = $1 ORDER BY id",
    ),
    ("logins", "SELECT created_at, valid_until FROM sessions WHERE user_id = $1 ORDER BY created_at"),
    (
        "posts",
        "SELECT thread_id, type, content, parent_id, original_thread_id, community_id, event_id, reply_permission,
            like_count, repost_count, bookmark_count, comment_count, share_count, view_count, archived_at, created_at,
            updated_at
        FROM threads WHERE user_id = $1 ORDER BY thread_id",
    ),
    (
        "polls",
        "SELECT p.thread_id, p.question, p.ends_at, o.label, o.vote_count FROM thread_polls p
        JOIN thread_poll_options o USING (poll_id) JOIN threads t USING (thread_id)
        WHERE t.user_id = $1 ORDER BY o.poll_id, o.position",
    ),
    (
        "votes",
        "SELECT p.thread_id, o.label, v.created_at FROM thread_poll_votes v
        JOIN thread_poll_options o USING (option_id) JOIN thread_polls p ON p.poll_id = v.poll_id
        WHERE v.user_id = $1 ORDER BY v.created_at",
    ),
    ("likes", "SELECT thread_id, created_at FROM likes WHERE user_id = $1 ORDER BY created_at"),
    ("saved_posts", "SELECT thread_id, created_at FROM bookmarks WHERE user_id = $1 ORDER BY created_at"),
    (
        "folders_of_saved_posts",
        "SELECT c.name, c.description, c.created_at, ARRAY(SELECT i.thread_id FROM bookmark_collection_items i
            WHERE i.collection_id = c.id ORDER BY i.created_at) AS posts
        FROM bookmark_collections c WHERE c.user_id = $1 ORDER BY c.id",
    ),
    ("posts_seen", "SELECT thread_id, times, seconds, seen_at FROM post_seen WHERE user_id = $1 ORDER BY seen_at"),
    ("posts_hidden", "SELECT thread_id, created_at FROM post_hidden WHERE user_id = $1 ORDER BY created_at"),
    (
        "following",
        "SELECT u.user_name, f.created_at FROM follows f JOIN users u ON u.user_id = f.following_id
        WHERE f.follower_id = $1 ORDER BY f.created_at",
    ),
    (
        "followers",
        "SELECT u.user_name, f.created_at FROM follows f JOIN users u ON u.user_id = f.follower_id
        WHERE f.following_id = $1 ORDER BY f.created_at",
    ),
    (
        "follow_requests_sent",
        "SELECT u.user_name, r.created_at FROM follow_requests r JOIN users u ON u.user_id = r.target_id
        WHERE r.requester_id = $1 ORDER BY r.created_at",
    ),
    (
        "blocked",
        "SELECT u.user_name, b.created_at FROM user_blocks b JOIN users u ON u.user_id = b.blocked_id
        WHERE b.blocker_id = $1 ORDER BY b.created_at",
    ),
    (
        "muted",
        "SELECT u.user_name, m.created_at FROM user_mutes m JOIN users u ON u.user_id = m.muted_user_id
        WHERE m.user_id = $1 ORDER BY m.created_at",
    ),
    (
        "communities",
        "SELECT c.name, m.role, m.joined_at FROM community_members m JOIN communities c USING (community_id)
        WHERE m.user_id = $1 ORDER BY m.joined_at",
    ),
    (
        "communities_made",
        "SELECT c.name, c.description, c.visibility, c.created_at, ARRAY(SELECT r.text FROM community_rules r
            WHERE r.community_id = c.community_id ORDER BY r.order_num) AS rules
        FROM communities c WHERE c.user_id = $1 ORDER BY c.community_id",
    ),
    (
        "requests_to_join",
        "SELECT c.name, r.status, r.created_at FROM community_requests r JOIN communities c USING (community_id)
        WHERE r.user_id = $1 ORDER BY r.created_at",
    ),
    (
        "banned_from",
        "SELECT c.name, b.reason, b.created_at FROM community_bans b JOIN communities c USING (community_id)
        WHERE b.user_id = $1 ORDER BY b.created_at",
    ),
    (
        "communities_on_top",
        "SELECT c.name, p.created_at FROM user_community_pins p JOIN communities c USING (community_id)
        WHERE p.user_id = $1 ORDER BY p.created_at",
    ),
    (
        "community_events_made",
        "SELECT c.name AS community, e.title, e.description, e.location, e.start_time, e.end_time, e.created_at
        FROM community_events e JOIN communities c USING (community_id)
        WHERE e.created_by_user_id = $1 ORDER BY e.id",
    ),
    (
        "invited_to_community_events",
        "SELECT e.title, i.created_at FROM community_event_invitees i
        JOIN community_events e ON e.id = i.community_event_id WHERE i.user_id = $1 ORDER BY i.created_at",
    ),
    (
        "comments_on_community_events",
        "SELECT e.title, c.content, c.created_at, c.updated_at FROM community_event_comments c
        JOIN community_events e ON e.id = c.community_event_id WHERE c.user_id = $1 ORDER BY c.id",
    ),
    (
        "reactions_to_community_events",
        "SELECT e.title, r.emoji, r.created_at FROM community_event_reactions r
        JOIN community_events e ON e.id = r.community_event_id WHERE r.user_id = $1 ORDER BY r.created_at",
    ),
    (
        "events",
        "SELECT title, description, location, type, status, start_time, end_time, created_at FROM events
        WHERE user_id = $1 ORDER BY created_at",
    ),
    (
        "events_joined",
        "SELECT e.title, p.joined_at FROM event_participants p JOIN events e ON e.id = p.event_id
        WHERE p.user_id = $1 ORDER BY p.joined_at",
    ),
    (
        "feeds",
        "SELECT f.name, f.topics, f.is_public, f.created_at, ARRAY(SELECT u.user_name FROM feed_people p
            JOIN users u USING (user_id) WHERE p.feed_id = f.feed_id ORDER BY 1) AS people
        FROM feeds f WHERE f.user_id = $1 ORDER BY f.feed_id",
    ),
    (
        "feeds_added",
        "SELECT f.name FROM feed_followers a JOIN feeds f USING (feed_id) WHERE a.user_id = $1 ORDER BY f.feed_id",
    ),
    ("deleted_by_you", "SELECT kind, name, created_at FROM deletions WHERE actor_user_id = $1 ORDER BY id"),
    (
        "gifs_in_posts",
        "SELECT m.thread_id AS post, m.gif_url, m.created_at FROM thread_media m JOIN threads t USING (thread_id)
        WHERE t.user_id = $1 AND m.gif_url <> '' ORDER BY m.media_id",
    ),
    (
        "chats",
        "SELECT m.room_id, r.type, r.name, m.joined_at, m.is_muted FROM chat_room_members m
        JOIN chat_rooms r USING (room_id) WHERE m.user_id = $1 ORDER BY m.joined_at",
    ),
    (
        "reactions_to_messages",
        "SELECT chat_id, emoji, created_at FROM chat_reactions WHERE user_id = $1 ORDER BY created_at",
    ),
    (
        "reports_sent",
        "SELECT about, explanation, status, created_at FROM reports WHERE reporter_id = $1 ORDER BY created_at",
    ),
    ("feedback", "SELECT type, body, status, created_at FROM feedbacks WHERE user_id = $1 ORDER BY created_at"),
];

/// Every file that the person uploaded.
const FILES: &str = "SELECT name FROM (
    SELECT m.object_name AS name FROM thread_media m JOIN threads t USING (thread_id) WHERE t.user_id = $1
    UNION ALL SELECT o.object_name FROM thread_poll_options o JOIN thread_polls p USING (poll_id)
        JOIN threads t USING (thread_id) WHERE t.user_id = $1
    UNION ALL SELECT m.object_name FROM chat_media m JOIN chats c USING (chat_id) WHERE c.sender_id = $1
    UNION ALL SELECT m.object_name FROM feedback_media m JOIN feedbacks f ON f.id = m.feedback_id WHERE f.user_id = $1
    UNION ALL SELECT avatar_object_name FROM user_profiles WHERE user_id = $1
    UNION ALL SELECT unnest(ARRAY[banner_object_name, document_object_name]) FROM events WHERE user_id = $1
    UNION ALL SELECT banner_object_name FROM communities WHERE user_id = $1
    UNION ALL SELECT banner_object_name FROM community_events WHERE created_by_user_id = $1
) files WHERE name <> ''";

/// Messages are those that the person wrote: what others wrote to them is the data of the others. The links to
/// private files end after a day.
pub async fn export(app: &App, email: &str) -> Result<Value> {
    let user = sqlx::query_scalar!("SELECT user_id FROM users WHERE email = $1", email.trim().to_lowercase())
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(user_not_found)?;
    let mut all = Map::new();
    for (name, sql) in PARTS {
        let part = format!("SELECT COALESCE(jsonb_agg(to_jsonb(part)), '[]') FROM ({sql}) part");
        let rows: Value = sqlx::query_scalar(AssertSqlSafe(part)).bind(user).fetch_one(&app.write).await?;
        all.insert((*name).into(), rows);
    }
    all.insert("messages".into(), messages::message::written_by(app, user).await?.into());
    let names: Vec<String> = sqlx::query_scalar(FILES).bind(user).fetch_all(&app.write).await?;
    let mut files = Vec::new();
    for name in names {
        files.push(app.files.address(&name).await?);
    }
    all.insert("files".into(), files.into());
    Ok(all.into())
}
