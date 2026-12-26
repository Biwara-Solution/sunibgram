use crate::{
    app::App,
    features::posts::{
        filter::WANTED,
        for_you::rank::{self, Candidate, Done, History},
        visible,
    },
    platform::error::Result,
};
use chrono::{DateTime, Utc};
use sqlx::AssertSqlSafe;
use std::{sync::LazyLock, time::Duration};

const SHARED_LASTS: Duration = Duration::from_secs(15);

/// The topics of the post in this table: its community and its hashtags.
fn topics(table: &str) -> String {
    format!(
        "(SELECT 'c' || {table}.community_id AS key WHERE {table}.community_id IS NOT NULL
        UNION ALL SELECT 'h' || h.hashtag_id FROM thread_hashtags h WHERE h.thread_id = {table}.thread_id)"
    )
}

/// What the student ($1) did since $2.
static HISTORY: LazyLock<String> = LazyLock::new(|| {
    use rank::*;
    let topics = topics("t");
    format!(
        "WITH acted AS (
            (SELECT thread_id, {POINTS_LIKE} AS person, 0 AS reply, 1.0 AS topic, created_at AS at FROM likes
                WHERE user_id = $1 AND created_at > $2 ORDER BY created_at DESC LIMIT 1000)
            UNION ALL (SELECT thread_id, 0, 0, 1.0, created_at FROM bookmarks
                WHERE user_id = $1 AND created_at > $2 ORDER BY created_at DESC LIMIT 1000)
            UNION ALL (SELECT parent_id, {POINTS_REPLY}, 1, 1.0, created_at FROM threads
                WHERE user_id = $1 AND created_at > $2 AND parent_id IS NOT NULL
                ORDER BY created_at DESC LIMIT 1000)
            UNION ALL (SELECT original_thread_id, {POINTS_SHARE}, 0, 0.0, created_at FROM threads
                WHERE user_id = $1 AND created_at > $2 AND type = 'REPOST' ORDER BY created_at DESC LIMIT 1000)
            UNION ALL (SELECT thread_id, 0, 0, CASE WHEN seconds = 0 THEN {POINTS_PASS} ELSE {POINTS_STAY} END, seen_at
                FROM post_seen WHERE user_id = $1 AND seen_at > now() - interval '7 days' AND times > 0
                    AND (seconds = 0 OR seconds >= {STAY_SECONDS}))
        ), weighed AS (
            SELECT t.thread_id, t.user_id, t.community_id, a.person * a.age AS person, a.reply, a.topic * a.age AS topic
            FROM (SELECT *, CASE WHEN at > now() - interval '15 minutes' THEN {LAST_15_MINUTES}
                WHEN at > now() - interval '1 hour' THEN {LAST_HOUR}
                WHEN at > now() - interval '7 days' THEN {LAST_WEEK}
                WHEN at > now() - interval '30 days' THEN {LAST_MONTH} ELSE 1 END AS age FROM acted) a
            JOIN threads t ON t.thread_id = a.thread_id
        )
        SELECT 'p' || user_id AS key, sum(person)::float8 AS points, sum(reply)::float8 AS replies
            FROM weighed WHERE person > 0 GROUP BY user_id
        UNION ALL SELECT topic.key, sum(t.topic)::float8, 0 FROM weighed t CROSS JOIN LATERAL {topics} topic
            WHERE t.topic <> 0 GROUP BY topic.key
        UNION ALL SELECT 'x' || marked.key, count(*), 0
            FROM post_hidden JOIN threads t ON t.thread_id = post_hidden.thread_id
            CROSS JOIN LATERAL (SELECT 'p' || t.user_id AS key UNION ALL SELECT key FROM {topics} topic) marked
            WHERE post_hidden.user_id = $1 AND post_hidden.created_at > $2 GROUP BY marked.key"
    )
});

/// The posts to rank for $1. Every source is small and newest or best first, so the cost does not grow with
/// the number of posts in the database. $2 is the oldest time, $3 the oldest time of an own post, $4 the
/// faculty, $5 the campus, $6 the popular posts and $7 the other posts that many students share.
static POOL: LazyLock<String> = LazyLock::new(|| {
    // Who may see a post is checked once, after gathering. Five copies of those rules cost the database more
    // time to plan than to run.
    let always = format!(
        " AND threads.created_at > $2 AND (threads.archived_at IS NULL OR threads.archived_at > now()) AND {}",
        *WANTED
    );
    let source = |from: &str, only: &str, order: &str, limit: i32| {
        format!(
            "(SELECT threads.thread_id, false AS popular FROM {from} WHERE {only}{always} ORDER BY {order} LIMIT {limit})"
        )
    };
    // Reads the newest posts of each person or community through the index, so posts by everyone else are
    // never looked at.
    let each = |owners: &str, column: &str, limit: i32| {
        format!(
            "({owners}) owner (id) CROSS JOIN LATERAL (SELECT * FROM threads t
                WHERE t.{column} = owner.id AND t.created_at > $2
                ORDER BY t.created_at DESC, t.thread_id DESC LIMIT {limit}) threads"
        )
    };
    let newest = "threads.created_at DESC, threads.thread_id DESC";
    let answered =
        "(threads.parent_id IS NULL OR threads.like_count + threads.repost_count + threads.comment_count > 0)";
    let stranger = format!("threads.user_id <> $1 AND threads.type <> 'REPOST' AND {answered}");
    let pool = [
        source(
            "threads",
            "threads.user_id = $1 AND threads.parent_id IS NULL AND threads.type <> 'REPOST'
                AND threads.created_at > $3",
            newest,
            5,
        ),
        source(&each("SELECT id FROM followed", "user_id", 20), answered, newest, 300),
        source(
            &each("SELECT community_id FROM community_members WHERE user_id = $1", "community_id", 100),
            &stranger,
            newest,
            200,
        ),
        source(
            "(SELECT * FROM liked LIMIT 300) liked JOIN threads ON threads.thread_id = liked.thread_id",
            &stranger,
            &format!("liked.people DESC, {newest}"),
            100,
        ),
        format!(
            "(SELECT threads.thread_id, shared.popular
                FROM (SELECT unnest($6::bigint[]) AS id, true AS popular UNION ALL SELECT unnest($7::bigint[]), false) shared
                JOIN threads ON threads.thread_id = shared.id WHERE threads.user_id <> $1{always})"
        ),
    ]
    .join(" UNION ALL ");
    format!(
        "WITH followed AS MATERIALIZED (
            SELECT following_id AS id FROM follows WHERE follower_id = $1 ORDER BY created_at DESC LIMIT 1000
        ), liked AS MATERIALIZED (
            SELECT recent.thread_id, count(*) AS people FROM (SELECT id FROM followed LIMIT 500) f
            CROSS JOIN LATERAL (SELECT thread_id FROM likes WHERE user_id = f.id AND created_at > now() - interval '3 days'
                ORDER BY created_at DESC LIMIT 20) recent
            GROUP BY recent.thread_id ORDER BY people DESC, recent.thread_id DESC LIMIT 1000
        ), pool AS ({pool})
        SELECT t.thread_id, t.user_id, t.created_at, t.popular,
            CASE WHEN t.type = 'REPOST' THEN t.original_thread_id END AS repost_of,
            p.like_count::float8 AS likes, p.comment_count::float8 AS replies,
            (p.repost_count + p.share_count)::float8 AS shares, p.bookmark_count::float8 AS saves,
            p.view_count::float8 AS views,
            (SELECT count(*) FROM reports WHERE reported_post_id = p.thread_id)::float8 AS reports,
            COALESCE(liked.people, 0) AS liked_by_followed, COALESCE(seen.times, 0)::integer AS seen,
            EXISTS (SELECT 1 FROM follows f WHERE f.follower_id = $1 AND f.following_id = t.user_id) AS followed,
            COALESCE((SELECT a.faculty_id = $4 FROM users a WHERE a.user_id = t.user_id), false) AS same_faculty,
            COALESCE((SELECT a.faculty_location_id = $5 FROM user_profiles a WHERE a.user_id = t.user_id), false)
                AS same_campus,
            EXISTS (SELECT 1 FROM community_members cm WHERE cm.community_id = t.community_id AND cm.user_id = $1)
                AS in_my_community,
            COALESCE((SELECT string_agg(key, ' ') FROM {topics} topic), '') AS topics
        FROM (SELECT threads.thread_id, threads.user_id, threads.community_id, threads.created_at, threads.type,
                threads.original_thread_id, found.popular
            FROM threads JOIN (SELECT thread_id, bool_or(popular) AS popular FROM pool GROUP BY thread_id) found
                ON found.thread_id = threads.thread_id
            WHERE {visible} AND {parent_visible}) t
        JOIN threads p ON p.thread_id = CASE WHEN t.type = 'REPOST' THEN t.original_thread_id ELSE t.thread_id END
        LEFT JOIN liked ON liked.thread_id = p.thread_id
        LEFT JOIN post_seen seen ON seen.user_id = $1 AND seen.thread_id = p.thread_id",
        topics = topics("p"),
        visible = *visible::VISIBLE,
        parent_visible = *visible::PARENT_VISIBLE,
    )
});

/// Sources that are the same for many students. When everybody opens the app at once they are read once,
/// not a thousand times. A little more than needed, because each student has seen some of them.
#[derive(Clone, Copy)]
enum Shared {
    Popular,
    New,
    Faculty(i64),
}

async fn shared(app: &App, source: Shared, since: DateTime<Utc>) -> Result<Vec<i64>> {
    let (name, of) = match source {
        Shared::Popular => ("popular", 0),
        Shared::New => ("new", 0),
        Shared::Faculty(id) => ("faculty", id),
    };
    let read = async || {
        let (only, order, limit) = match source {
            Shared::Popular => ("threads.feed_score > 0", "threads.feed_score DESC,", 240),
            Shared::New => ("true", "", 120),
            // OFFSET 0: check each new post, do not list the whole faculty.
            Shared::Faculty(_) => (
                "threads.created_at > now() - interval '2 days' AND EXISTS (SELECT 1 FROM users m
                    WHERE m.user_id = threads.user_id AND m.faculty_id = $2 OFFSET 0)",
                "",
                120,
            ),
        };
        let list = format!(
            "SELECT threads.thread_id FROM threads WHERE threads.type <> 'REPOST' AND threads.created_at > $1
                AND (threads.parent_id IS NULL OR threads.like_count + threads.repost_count + threads.comment_count > 0)
                AND (threads.archived_at IS NULL OR threads.archived_at > now()) AND {only}
            ORDER BY {order} threads.created_at DESC, threads.thread_id DESC LIMIT {limit}"
        );
        Ok(sqlx::query_scalar(AssertSqlSafe(list)).bind(since).bind(of).fetch_all(&app.read).await?)
    };
    app.cache.shared_list(&format!("feed:shared:{name}:{of}"), SHARED_LASTS, read).await
}

/// Reads the posts to rank for one student.
pub async fn gather(app: &App, viewer: i64, now: DateTime<Utc>) -> Result<Vec<Candidate>> {
    let me = sqlx::query!(
        "SELECT u.faculty_id, p.faculty_location_id FROM users u JOIN user_profiles p ON p.user_id = u.user_id
        WHERE u.user_id = $1",
        viewer
    )
    .fetch_optional(&app.read)
    .await?;
    let (faculty, campus) = me.map_or((None, None), |me| (me.faculty_id, me.faculty_location_id));
    let since = now - rank::MOST_AGE;
    let popular = shared(app, Shared::Popular, since).await?;
    let mut others = shared(app, Shared::New, since).await?;
    if let Some(faculty) = faculty {
        others.extend(shared(app, Shared::Faculty(faculty), since).await?);
    }
    Ok(sqlx::query_as(AssertSqlSafe(POOL.as_str()))
        .bind(viewer)
        .bind(since)
        .bind(now - rank::OWN_FIRST)
        .bind(faculty)
        .bind(campus)
        .bind(popular)
        .bind(others)
        .fetch_all(&app.read)
        .await?)
}

pub(in crate::features::posts) async fn history(app: &App, viewer: i64, now: DateTime<Utc>) -> Result<History> {
    let rows: Vec<(String, f64, f64)> = sqlx::query_as(AssertSqlSafe(HISTORY.as_str()))
        .bind(viewer)
        .bind(now - rank::HISTORY_AGE)
        .fetch_all(&app.read)
        .await?;
    Ok(rows.into_iter().map(|(key, points, replies)| (key, Done { points, replies })).collect())
}
