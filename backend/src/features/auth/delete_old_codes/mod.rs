use crate::{app::App, platform::error::Result};

/// Codes stay for a week, so a question about an email can be answered.
pub async fn delete_old(app: App) -> Result<()> {
    sqlx::query!("DELETE FROM verification_codes WHERE expires_at < now() - interval '7 days'")
        .execute(&app.write)
        .await?;
    Ok(())
}
