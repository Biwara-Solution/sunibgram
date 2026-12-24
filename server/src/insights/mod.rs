//! What an author learns about their own posts: totals only, never who.

use std::collections::HashMap;

use axum::{Json, Router, extract::State, routing::get};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    app::App,
    core::{
        error::{Result, forbidden, invalid},
        http::{Me, Path, Query},
        text,
    },
    posts::post_not_found,
};

const PERIODS: [i32; 3] = [7, 30, 90];
const USUAL_PERIOD: i32 = 30;

pub fn routes() -> Router<App> {
    Router::new().route("/insights", get(summary)).route("/insights/posts/{id}", get(one))
}

#[derive(Serialize)]
struct Viewed {
    id: i64,
    content: String,
    created_at: String,
    views: i64,
}

#[derive(Serialize)]
struct Summary {
    has_posts: bool,
    views: i64,
    /// The same number of days before. Null when views were not counted yet for all of them.
    views_before: Option<i64>,
    /// Set when counting views began inside the period.
    counted_since: Option<String>,
    places: HashMap<String, i64>,
    most_viewed: Vec<Viewed>,
    repliers: i64,
    likes: i64,
    reposts: i64,
    new_followers: i64,
}

#[derive(Deserialize)]
struct Period {
    days: Option<String>,
}

fn period(asked: Option<&str>) -> Result<i32> {
    let days = asked.and_then(|days| days.parse().ok()).unwrap_or(USUAL_PERIOD);
    if PERIODS.contains(&days) { Ok(days) } else { Err(invalid("bad_request", "invalid number of days")) }
}

/// Views are counted from the day the database was made.
async fn counted_since(app: &App) -> Result<DateTime<Utc>> {
    let since =
        sqlx::query_scalar!("SELECT installed_on FROM _sqlx_migrations WHERE version = 1").fetch_one(&app.read).await?;
    Ok(since)
}

/// Days begin at midnight in Jakarta. A period of 7 days is today and the 6 days before.
async fn summary(State(app): State<App>, me: Me, Query(asked): Query<Period>) -> Result<Json<Summary>> {
    let days = period(asked.days.as_deref())?;
    let since = counted_since(&app).await?;
    let totals = sqlx::query!(
        r#"WITH start AS (
            SELECT (((now() AT TIME ZONE 'Asia/Jakarta')::date - $2::integer + 1)::timestamp
                AT TIME ZONE 'Asia/Jakarta') AS at)
        SELECT $3::timestamptz > start.at AS "in_period!",
            $3::timestamptz > start.at - make_interval(days => $2) AS "in_both!",
            EXISTS (SELECT 1 FROM threads WHERE user_id = $1 AND type <> 'REPOST') AS "has_posts!",
            (SELECT count(DISTINCT r.user_id) FROM threads t JOIN threads r ON r.parent_id = t.thread_id
                WHERE t.user_id = $1 AND r.user_id <> $1 AND r.created_at >= start.at) AS "repliers!",
            (SELECT count(*) FROM threads t JOIN likes l ON l.thread_id = t.thread_id
                WHERE t.user_id = $1 AND l.user_id <> $1 AND l.created_at >= start.at) AS "likes!",
            (SELECT count(*) FROM threads t JOIN threads r ON r.original_thread_id = t.thread_id
                WHERE t.user_id = $1 AND r.user_id <> $1 AND r.created_at >= start.at) AS "reposts!",
            (SELECT count(*) FROM follows WHERE following_id = $1 AND created_at >= start.at) AS "new_followers!"
        FROM start"#,
        me.id,
        days,
        since
    )
    .fetch_one(&app.read);
    let places = sqlx::query!(
        r#"WITH start AS (SELECT (now() AT TIME ZONE 'Asia/Jakarta')::date - $2::integer + 1 AS day)
        SELECT place, COALESCE(sum(views) FILTER (WHERE post_views.day >= start.day), 0) AS "views!",
            COALESCE(sum(views) FILTER (WHERE post_views.day < start.day), 0) AS "past!"
        FROM post_views, start WHERE author_id = $1 AND post_views.day >= start.day - $2::integer
        GROUP BY place"#,
        me.id,
        days
    )
    .fetch_all(&app.read);
    let most = sqlx::query!(
        r#"SELECT t.thread_id, t.content, t.created_at, top.views AS "views!" FROM (
            SELECT thread_id, sum(views) AS views FROM post_views
            WHERE author_id = $1 AND day >= (now() AT TIME ZONE 'Asia/Jakarta')::date - $2::integer + 1
            GROUP BY thread_id ORDER BY views DESC, thread_id DESC LIMIT 3) top
        JOIN threads t ON t.thread_id = top.thread_id ORDER BY top.views DESC, t.thread_id DESC"#,
        me.id,
        days
    )
    .fetch_all(&app.read);
    let (totals, places, most) = tokio::try_join!(totals, places, most)?;

    Ok(Json(Summary {
        has_posts: totals.has_posts,
        views: places.iter().map(|place| place.views).sum(),
        views_before: (!totals.in_both).then(|| places.iter().map(|place| place.past).sum()),
        counted_since: totals.in_period.then(|| text::time(since)),
        places: places.into_iter().filter(|place| place.views > 0).map(|place| (place.place, place.views)).collect(),
        most_viewed: most
            .into_iter()
            .map(|post| Viewed {
                id: post.thread_id,
                content: post.content,
                created_at: text::time(post.created_at),
                views: post.views,
            })
            .collect(),
        repliers: totals.repliers,
        likes: totals.likes,
        reposts: totals.reposts,
        new_followers: totals.new_followers,
    }))
}

#[derive(Serialize)]
struct OfPost {
    views: i64,
    profile_visits: i32,
    follows: i32,
    /// Set when the post is older than counting.
    counted_since: Option<String>,
}

async fn one(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<OfPost>> {
    let since = counted_since(&app).await?;
    let post = sqlx::query!(
        r#"SELECT user_id, profile_visits, follows_from, created_at,
            COALESCE((SELECT sum(views) FROM post_views v WHERE v.thread_id = t.thread_id), 0) AS "views!"
        FROM threads t WHERE thread_id = $1"#,
        id
    )
    .fetch_optional(&app.read)
    .await?
    .ok_or_else(post_not_found)?;
    if post.user_id != me.id {
        return Err(forbidden("not_your_post", "forbidden"));
    }
    Ok(Json(OfPost {
        views: post.views,
        profile_visits: post.profile_visits,
        follows: post.follows_from,
        counted_since: (post.created_at < since).then(|| text::time(since)),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_three_periods() {
        assert_eq!(period(None).unwrap(), 30);
        assert_eq!(period(Some("week")).unwrap(), 30);
        assert_eq!(period(Some("7")).unwrap(), 7);
        assert!(period(Some("365")).is_err());
    }
}
