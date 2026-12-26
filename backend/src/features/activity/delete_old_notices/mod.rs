use crate::{app::App, platform::error::Result};

/// Deletes notices after half a year. Requests stay, because they wait for an answer.
pub async fn delete_old(app: App) -> Result<()> {
    loop {
        let mut change = app.write.begin().await?;
        // The last part reads the whole table. An index on created_at would slow every notice instead.
        sqlx::query!("SET LOCAL statement_timeout = '5min'").execute(&mut *change).await?;
        let deleted = sqlx::query!(
            "DELETE FROM notifications WHERE id = ANY(ARRAY(
                SELECT id FROM notifications WHERE created_at < now() - interval '180 days'
                    AND type NOT IN ('follow_request', 'community_request') LIMIT 10000))"
        )
        .execute(&mut *change)
        .await?;
        change.commit().await?;
        if deleted.rows_affected() < 10_000 {
            return Ok(());
        }
    }
}
