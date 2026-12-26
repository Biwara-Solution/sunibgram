use crate::{app::App, platform::error::Result};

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
