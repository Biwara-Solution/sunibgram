use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Path, Query},
    },
};
use axum::{extract::State, http::StatusCode};
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Visit {
    #[serde(default)]
    followed: bool,
}

/// Counts that the reader opened the profile of the author from a post, or followed them from it. A row of
/// someone who only opened the post by its link has 0 times, so it does not count as a view in the feed.
pub(super) async fn mark_visit(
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
