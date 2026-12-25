use crate::{app::App, platform::error::Result};

/// Sessions that nobody uses any more.
pub async fn delete_old_sessions(app: App) -> Result<()> {
    sqlx::query!("DELETE FROM sessions WHERE valid_until < now()").execute(&app.write).await?;
    Ok(())
}
