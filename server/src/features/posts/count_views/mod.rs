use crate::{app::App, platform::error::Result};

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
