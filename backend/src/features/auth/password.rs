use super::code::{self, Kind};
use crate::{
    app::App,
    features::people,
    platform::{error::Result, session},
};

/// Changes a password that a verified code allows, and signs out every session but one.
pub(super) async fn set_password(
    app: &App,
    user: i64,
    email: &str,
    password: &str,
    code: Kind,
    except: &str,
) -> Result<()> {
    let password = session::hash_password(password).await?;
    let mut change = app.write.begin().await?;
    let changed = sqlx::query!("UPDATE users SET password = $1, updated_at = now() WHERE user_id = $2", password, user)
        .execute(&mut *change)
        .await?;
    if changed.rows_affected() == 0 {
        return Err(people::user_not_found());
    }
    code::used_up(&mut change, email, code).await?;
    // In the same change, so the password is never new while a stranger is still signed in.
    let ended = sqlx::query_scalar!("DELETE FROM sessions WHERE user_id = $1 AND id <> $2 RETURNING id", user, except)
        .fetch_all(&mut *change)
        .await?;
    change.commit().await?;
    session::forget(app, ended).await;
    // Again: somebody can sign in with the old password up to the moment it changes.
    session::end_all(app, user, except).await
}
