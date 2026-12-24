//! What the server adds to the database when it starts.

use crate::{
    app::App,
    auth::{NewAccount, add_account, has_email},
    core::{
        error::Result,
        session::{ADMIN, hash_password},
    },
};

pub async fn start(app: &App) -> std::result::Result<(), String> {
    first_admin(app).await.map_err(|error| format!("no first admin: {}", error.message))
}

/// Makes the admin from the settings, once.
async fn first_admin(app: &App) -> Result<()> {
    let admin = &app.config.admin;
    if admin.email.is_empty() || admin.password.is_empty() || admin.username.is_empty() {
        tracing::warn!("ADMIN_EMAIL, ADMIN_PASSWORD or ADMIN_USERNAME is empty: no admin is made");
        return Ok(());
    }
    if has_email(app, &admin.email).await? {
        return Ok(());
    }
    let password = hash_password(&admin.password).await?;
    let new = NewAccount {
        name: &admin.name,
        username: &admin.username,
        email: &admin.email,
        password: &password,
        role: ADMIN,
        onboarded: true,
        ..Default::default()
    };
    let mut db = app.write.acquire().await?;
    add_account(&mut db, &new).await?;
    tracing::info!("the first admin is made");
    Ok(())
}
