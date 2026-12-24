//! The demo data, and the start on a database.

use sqlx::{AssertSqlSafe, ConnectOptions, PgPool};
use sunibgram::{
    core::{config::Database, db},
    seed,
};

use crate::{posts::number, site::Site};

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

#[sqlx::test(migrations = "./migrations")]
async fn the_demo_data_loads_once_and_its_counters_equal_its_rows(db: PgPool) {
    let site = Site::with(db, |config| config.demo_password = Some("Demo-password-1".into())).await;
    seed::start(&site.app).await.unwrap();
    let rows = "SELECT (SELECT count(*) FROM users) + (SELECT count(*) FROM threads) + (SELECT count(*) FROM chats)";
    let made = number(&site, rows).await;
    assert!(made > 0);
    seed::start(&site.app).await.unwrap();
    assert_eq!(number(&site, rows).await, made);
    let drift: Vec<String> = sqlx::query_scalar(AssertSqlSafe(DRIFT)).fetch_all(site.db()).await.unwrap();
    assert!(drift.is_empty(), "{drift:?}");
}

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

#[sqlx::test(migrations = false)]
async fn a_database_from_the_go_version_is_refused(db: PgPool) {
    let site_settings = settings(&db);
    sqlx::raw_sql("CREATE TABLE threads (thread_id bigint)").execute(&db).await.unwrap();
    let refused = db::migrate(&site_settings).await.unwrap_err();
    assert!(refused.contains("Go version"), "{refused}");
    sqlx::raw_sql("DROP TABLE threads").execute(&db).await.unwrap();
    for _ in 0..2 {
        db::migrate(&site_settings).await.unwrap();
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn every_table_says_what_it_is(db: PgPool) {
    let site = Site::new(db).await;
    let silent: Vec<String> = sqlx::query_scalar(
        "SELECT c.relname::text FROM pg_class c WHERE c.relkind = 'r' AND c.relnamespace = 'public'::regnamespace
            AND c.relname <> '_sqlx_migrations' AND obj_description(c.oid) IS NULL",
    )
    .fetch_all(site.db())
    .await
    .unwrap();
    assert!(silent.is_empty(), "{silent:?}");
}
