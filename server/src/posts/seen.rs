//! What students saw and hid, and the numbers that the feed and Insights make of it.

use axum::{Router, extract::State, http::StatusCode, routing::post};
use serde::{Deserialize, Serialize};

use super::visible::find_visible;
use crate::{
    app::App,
    core::{
        error::{Result, invalid},
        http::{Json, Me, Path, Query},
    },
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/threads/seen", post(mark_seen))
        .route("/threads/{id}/visit", post(mark_visit))
        .route("/threads/{id}/hide", post(hide).delete(unhide))
}

#[derive(Deserialize)]
struct Seen {
    posts: Vec<SeenPost>,
}

#[derive(Serialize, Deserialize)]
struct SeenPost {
    id: i64,
    #[serde(default)]
    seconds: i32,
    #[serde(default)]
    from: String,
}

impl SeenPost {
    /// Corrects what the app sent. Passing a post outside the feeds says nothing about its topic: the reader
    /// was looking for something else.
    fn clean(&mut self) {
        self.seconds = self.seconds.clamp(0, 600);
        match self.from.as_str() {
            "for_you" | "following" | "faculty" => return,
            "profile" | "search" => {}
            _ => self.from = "other".to_owned(),
        }
        self.seconds = self.seconds.max(1);
    }
}

/// Saves which posts were on screen and for how long. A repost counts as the post behind it. The author's
/// own look does not count. [`count_views`] adds the first views to the counters later.
async fn mark_seen(State(app): State<App>, me: Me, Json(mut seen): Json<Seen>) -> Result<StatusCode> {
    if seen.posts.is_empty() || seen.posts.len() > 50 {
        return Err(invalid("bad_request", "invalid request body"));
    }
    seen.posts.iter_mut().for_each(SeenPost::clean);
    let mut change = app.write.begin().await?;
    // Does not wait for the disk. A crash can lose the views of the last moment.
    sqlx::query!("SET LOCAL synchronous_commit = off").execute(&mut *change).await?;
    sqlx::query!(
        r#"WITH looked AS (
            SELECT p.thread_id, sum(i.seconds) AS seconds, min(i."from") AS place
            FROM jsonb_to_recordset($2) AS i (id bigint, seconds integer, "from" text)
            JOIN threads t ON t.thread_id = i.id
            JOIN threads p ON p.thread_id = CASE WHEN t.type = 'REPOST' THEN t.original_thread_id ELSE t.thread_id END
            WHERE p.user_id <> $1
            GROUP BY p.thread_id
        ), saved AS (
            INSERT INTO post_seen (user_id, thread_id, seconds)
            SELECT $1, thread_id, LEAST(600, seconds) FROM looked ORDER BY thread_id
            ON CONFLICT (user_id, thread_id) DO UPDATE SET
                times = LEAST(post_seen.times + 1, 100),
                seconds = LEAST(post_seen.seconds + excluded.seconds, 3600),
                seen_at = now()
            RETURNING thread_id, times
        )
        INSERT INTO new_views (thread_id, day, place)
        SELECT thread_id, CAST(now() AT TIME ZONE 'Asia/Jakarta' AS date), place
        FROM saved JOIN looked USING (thread_id) WHERE times = 1"#,
        me.id,
        sqlx::types::Json(&seen.posts) as _
    )
    .execute(&mut *change)
    .await?;
    change.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Adds the new views to the counters of the posts and to the days in Insights.
pub async fn count_views(app: App) -> Result<()> {
    sqlx::query!(
        "WITH taken AS (
            DELETE FROM new_views RETURNING thread_id, day, place
        ), posts AS (
            SELECT t.thread_id, t.user_id FROM threads t
            WHERE t.thread_id IN (SELECT thread_id FROM taken) ORDER BY t.thread_id FOR NO KEY UPDATE
        ), counted AS (
            UPDATE threads t SET view_count = t.view_count + n.views
            FROM (SELECT thread_id, count(*) AS views FROM taken JOIN posts USING (thread_id) GROUP BY thread_id) n
            WHERE t.thread_id = n.thread_id
        )
        INSERT INTO post_views (thread_id, day, place, author_id, views)
        SELECT thread_id, day, place, user_id, count(*) FROM taken JOIN posts USING (thread_id)
        GROUP BY thread_id, day, place, user_id
        ON CONFLICT (thread_id, day, place) DO UPDATE SET views = post_views.views + excluded.views"
    )
    .execute(&app.write)
    .await?;
    Ok(())
}

/// The raw score, without age: the ranking applies the age when it reads. Rows that did not change are
/// skipped. A post that someone likes or views right now waits for the next minute: waiting for it here
/// could make both block each other.
pub async fn score_posts(app: App) -> Result<()> {
    sqlx::query!(
        "WITH scored AS (
            SELECT thread_id, (like_count + 3 * comment_count + 5 * repost_count + 4 * bookmark_count
                + 2 * share_count)::float8 AS score
            FROM threads WHERE created_at > now() - interval '7 days'
        ), changed AS (
            SELECT t.thread_id, scored.score FROM threads t JOIN scored USING (thread_id)
            WHERE t.feed_score <> scored.score ORDER BY t.thread_id FOR NO KEY UPDATE OF t SKIP LOCKED
        )
        UPDATE threads t SET feed_score = changed.score FROM changed WHERE t.thread_id = changed.thread_id"
    )
    .execute(&app.write)
    .await?;
    Ok(())
}

/// Deletes who saw what 30 days after the last time, as the Privacy page promises. In small parts, so
/// readers never wait long.
pub async fn delete_old(app: App) -> Result<()> {
    loop {
        let mut change = app.write.begin().await?;
        // One part may read the whole table. An index on seen_at would slow every view instead.
        sqlx::query!("SET LOCAL statement_timeout = '5min'").execute(&mut *change).await?;
        let deleted = sqlx::query!(
            "DELETE FROM post_seen WHERE ctid = ANY(ARRAY(
                SELECT ctid FROM post_seen WHERE seen_at < now() - interval '30 days' LIMIT 10000))"
        )
        .execute(&mut *change)
        .await?;
        change.commit().await?;
        if deleted.rows_affected() < 10_000 {
            return Ok(());
        }
    }
}

#[derive(Deserialize)]
struct Visit {
    #[serde(default)]
    followed: bool,
}

/// Counts that the reader opened the profile of the author from a post, or followed them from it. A row of
/// someone who only opened the post by its link has 0 times, so it does not count as a view in the feed.
async fn mark_visit(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Query(visit): Query<Visit>,
) -> Result<StatusCode> {
    let marking = if visit.followed {
        sqlx::query!(
            "WITH marked AS (
                INSERT INTO post_seen (user_id, thread_id, times, followed)
                SELECT $1, p.thread_id, 0, true FROM threads t JOIN threads p
                    ON p.thread_id = CASE WHEN t.type = 'REPOST' THEN t.original_thread_id ELSE t.thread_id END
                WHERE t.thread_id = $2 AND p.user_id <> $1
                    AND EXISTS (SELECT 1 FROM follows f WHERE f.follower_id = $1 AND f.following_id = p.user_id)
                ON CONFLICT (user_id, thread_id) DO UPDATE SET followed = true WHERE NOT post_seen.followed
                RETURNING thread_id
            )
            UPDATE threads SET follows_from = follows_from + 1 WHERE thread_id IN (SELECT thread_id FROM marked)",
            me.id,
            id
        )
    } else {
        sqlx::query!(
            "WITH marked AS (
                INSERT INTO post_seen (user_id, thread_id, times, opened_profile)
                SELECT $1, p.thread_id, 0, true FROM threads t JOIN threads p
                    ON p.thread_id = CASE WHEN t.type = 'REPOST' THEN t.original_thread_id ELSE t.thread_id END
                WHERE t.thread_id = $2 AND p.user_id <> $1
                ON CONFLICT (user_id, thread_id) DO UPDATE SET opened_profile = true WHERE NOT post_seen.opened_profile
                RETURNING thread_id
            )
            UPDATE threads SET profile_visits = profile_visits + 1 WHERE thread_id IN (SELECT thread_id FROM marked)",
            me.id,
            id
        )
    };
    marking.execute(&app.write).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The Not interested button.
async fn hide(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<StatusCode> {
    let post = find_visible(&app, me.id, id).await?;
    sqlx::query!("INSERT INTO post_hidden (user_id, thread_id) VALUES ($1, $2) ON CONFLICT DO NOTHING", me.id, post.id)
        .execute(&app.write)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn unhide(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<StatusCode> {
    sqlx::query!(
        "DELETE FROM post_hidden WHERE user_id = $1 AND thread_id IN (
            SELECT CASE WHEN type = 'REPOST' THEN original_thread_id ELSE thread_id END FROM threads
            WHERE thread_id = $2)",
        me.id,
        id
    )
    .execute(&app.write)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_app_sent_is_corrected() {
        for (seconds, from, clean, place) in [
            (0, "for_you", 0, "for_you"),
            (0, "search", 1, "search"),
            (-5, "elsewhere", 1, "other"),
            (9999, "faculty", 600, "faculty"),
        ] {
            let mut seen = SeenPost { id: 1, seconds, from: from.to_owned() };
            seen.clean();
            assert_eq!((seen.seconds, seen.from.as_str()), (clean, place));
        }
    }
}
