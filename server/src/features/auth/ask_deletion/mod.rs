use super::{
    code::WRONG,
    leaving::{hidden, hide},
    sign_in,
};
use crate::{
    app::App,
    features::people::person::user_not_found,
    platform::{
        error::{Result, invalid},
        http::{self, Me},
        session,
    },
};
use axum::{Json, extract::State};
use axum_extra::extract::cookie::CookieJar;
use chrono::{TimeDelta, Utc};
use serde::Deserialize;
use serde_json::{Value, json};

/// The Privacy and Help pages and the window in Settings say 30 days too.
const WAIT: TimeDelta = TimeDelta::days(30);

#[derive(Deserialize)]
pub struct Password {
    password: String,
}

pub async fn start_deletion(
    State(app): State<App>,
    me: Me,
    jar: CookieJar,
    http::Json(sent): http::Json<Password>,
) -> Result<(CookieJar, Json<Value>)> {
    let attempt = format!("delete:{}", me.id);
    WRONG.allow(&app.cache, &attempt).await?;
    let account = sqlx::query!("SELECT email, password FROM users WHERE user_id = $1", me.id)
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(user_not_found)?;
    if !session::password_fits(&sent.password, &account.password).await? {
        return Err(invalid("wrong_password", "wrong password"));
    }
    WRONG.take_back(&app.cache, &attempt).await;
    let at = Utc::now() + WAIT;
    let mut change = hide(&app, me.id).await?;
    // An account that an admin closed stays closed.
    let marked = sqlx::query!("UPDATE users SET delete_after = $1 WHERE user_id = $2 AND closed_at IS NULL", at, me.id)
        .execute(&mut *change)
        .await?;
    if marked.rows_affected() == 0 {
        return Err(user_not_found());
    }
    hidden(&app, change, me.id).await?;
    if app.mail.deletion_planned(&account.email, at).await.is_err() {
        tracing::error!("the email about a planned deletion is not sent");
    }
    let answer = json!({ "message": "account deletion started", "delete_after": at });
    Ok((sign_in::no_cookie(jar), Json(answer)))
}
