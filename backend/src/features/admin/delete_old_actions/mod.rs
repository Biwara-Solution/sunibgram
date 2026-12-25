use crate::{app::App, platform::error::Result};

pub async fn delete_old(app: App) -> Result<()> {
    sqlx::query!("DELETE FROM admin_actions WHERE created_at < now() - interval '1 year'").execute(&app.write).await?;
    Ok(())
}
