use super::leaving::forget;
use crate::{app::App, platform::error::Result};

/// Stops the deletion of an account. False when it is too late.
pub async fn keep(app: &App, user: i64) -> Result<bool> {
    let kept = sqlx::query!(
        "UPDATE users SET delete_after = NULL
        WHERE user_id = $1 AND closed_at IS NULL AND (delete_after IS NULL OR delete_after > now())",
        user
    )
    .execute(&app.write)
    .await?;
    forget(app, user).await;
    Ok(kept.rows_affected() == 1)
}
