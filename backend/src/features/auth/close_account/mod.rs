use super::leaving::{forget, hidden, hide};
use crate::{
    app::App,
    features::people::person::user_not_found,
    platform::{
        error::{Result, invalid},
        session::ADMIN,
        text,
    },
};

/// For admins.
pub async fn close(app: &App, admin: i64, user: i64, reason: &str) -> Result<()> {
    let reason = reason.trim();
    if reason.is_empty() {
        return Err(invalid("reason_required", "write a reason"));
    }
    if text::length(reason) > 500 {
        return Err(invalid("reason_too_long", "the reason must be 500 characters or less"));
    }
    let email = sqlx::query_scalar!("SELECT email FROM users WHERE user_id = $1", user)
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(user_not_found)?;
    let mut change = hide(app, user).await?;
    let marked = sqlx::query!(
        "UPDATE users SET delete_after = '9999-01-01', closed_at = now(), closed_by = $1, closed_reason = $2
        WHERE user_id = $3 AND delete_after IS NULL AND role_id <> (SELECT role_id FROM roles WHERE name = $4)",
        admin,
        reason,
        user,
        ADMIN
    )
    .execute(&mut *change)
    .await?;
    if marked.rows_affected() == 0 {
        return Err(invalid("cannot_close", "this account cannot be closed"));
    }
    hidden(app, change, user).await?;
    if app.mail.account_closed(&email, reason).await.is_err() {
        tracing::error!("the email about a closed account is not sent");
    }
    Ok(())
}

pub async fn reopen(app: &App, user: i64) -> Result<()> {
    let opened = sqlx::query!(
        "UPDATE users SET delete_after = NULL, closed_at = NULL, closed_by = NULL, closed_reason = NULL
        WHERE user_id = $1 AND closed_at IS NOT NULL",
        user
    )
    .execute(&app.write)
    .await?;
    if opened.rows_affected() == 0 {
        return Err(invalid("not_closed", "this account is not closed"));
    }
    forget(app, user).await;
    Ok(())
}
