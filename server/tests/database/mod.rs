//! The demo data, and the start on a database.

mod demo;
mod migrate;
mod schema;

use crate::{posts::number, support::Site};
use sqlx::{AssertSqlSafe, ConnectOptions, PgPool};
use sunibgram::{
    app::seed,
    platform::{config::Database, db},
};

/// Each row is a counter that differs from the rows it counts.
const DRIFT: &str = "
    SELECT 'followers' FROM users u WHERE follower_count <> (SELECT count(*) FROM follows f WHERE f.following_id = u.user_id)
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
        WHERE total_votes <> (SELECT count(*) FROM thread_poll_votes v WHERE v.poll_id = p.poll_id)";

/// The settings of the database of this test.
fn settings(db: &PgPool) -> Database {
    let options = db.connect_options();
    Database {
        host: options.get_host().to_owned(),
        port: options.get_port(),
        user: options.get_username().to_owned(),
        password: decoded(options.to_url_lossy().password().unwrap_or_default()),
        name: options.get_database().expect("a test has its own database").to_owned(),
        ssl_mode: "prefer".into(),
        max_connections: 5,
    }
}

/// A password as it was before it went into an address.
fn decoded(encoded: &str) -> String {
    let mut parts = encoded.split('%');
    let mut bytes = parts.next().unwrap_or_default().as_bytes().to_vec();
    for part in parts {
        bytes.extend(hex::decode(&part[..2]).expect("two digits after %"));
        bytes.extend(&part.as_bytes()[2..]);
    }
    String::from_utf8(bytes).expect("a password is text")
}
