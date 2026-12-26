use crate::{app::App, platform::error::Result};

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
