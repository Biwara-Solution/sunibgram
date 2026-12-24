//! The hashtags that many people use now.

use axum::{Json, Router, extract::State, routing::get};
use serde::{Deserialize, Serialize};

use crate::{
    app::App,
    core::{cache::USUAL, error::Result},
    people::stays,
};

const MOST: i64 = 5;
/// With fewer topics than this in a day, the list covers a week.
const ENOUGH: usize = 3;

pub fn routes() -> Router<App> {
    Router::new().route("/hashtags/topics", get(topics))
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
struct Topic {
    name: String,
    posts: i64,
    /// The faculty of more than half of the posts, or empty.
    faculty: String,
}

#[derive(Serialize, Deserialize)]
struct Topics {
    days: i32,
    data: Vec<Topic>,
}

async fn topics(State(app): State<App>) -> Result<Json<Topics>> {
    let topics = app.cache.or_read("topics", USUAL, async || read(&app).await).await?;
    Ok(Json(topics))
}

/// Everyone gets the same list, so only posts that everyone may see count.
async fn read(app: &App) -> Result<Topics> {
    let sql = format!(
        "WITH posts AS (
            SELECT th.hashtag_id, t.user_id, f.faculty_name AS faculty
            FROM threads t
            JOIN thread_hashtags th ON th.thread_id = t.thread_id
            JOIN users u ON u.user_id = t.user_id
            LEFT JOIN faculties f ON f.faculty_id = u.faculty_id
            WHERE t.created_at > now() - make_interval(days => $1)
                AND NOT u.is_private AND {stays}
                AND (t.community_id IS NULL OR EXISTS (SELECT 1 FROM communities c
                    WHERE c.community_id = t.community_id AND c.visibility = 'PUBLIC'))
                AND (t.archived_at IS NULL OR t.archived_at > now())
                AND NOT EXISTS (SELECT 1 FROM threads first
                    WHERE first.thread_id = t.root_id AND first.archived_at <= now())
        ), topics AS (
            SELECT hashtag_id, count(*) AS posts FROM posts GROUP BY hashtag_id
            HAVING count(DISTINCT user_id) > 1 ORDER BY posts DESC, hashtag_id LIMIT {MOST}
        )
        SELECT h.name, topics.posts,
            COALESCE((SELECT p.faculty FROM posts p WHERE p.hashtag_id = topics.hashtag_id
                GROUP BY p.faculty HAVING count(*) * 2 > topics.posts), '') AS faculty
        FROM topics JOIN hashtags h ON h.id = topics.hashtag_id
        ORDER BY topics.posts DESC, h.name",
        stays = stays("t.user_id")
    );
    let mut topics = Topics { days: 1, data: Vec::new() };
    for days in [1, 7] {
        topics.days = days;
        topics.data = sqlx::query_as(sqlx::AssertSqlSafe(sql.as_str())).bind(days).fetch_all(&app.read).await?;
        if topics.data.len() >= ENOUGH {
            break;
        }
    }
    Ok(topics)
}
