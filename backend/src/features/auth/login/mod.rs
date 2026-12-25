use super::{keep_account, rules::clean_email, sign_in::open_session};
use crate::{
    app::App,
    platform::{
        cache::DAY,
        error::{Error, Result, forbidden},
        http::{self, ClientIp},
        limits::Limit,
        session,
    },
};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header},
};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const WRONG_LOGIN: Limit = Limit::new("login_fail", 10, 15 * 60);

const ALERTS: Limit = Limit::new("login_alerts", 5, 24 * 60 * 60);

/// For everyone together. The number is a part of `CODES_PER_DAY`.
const ALERTS_OF_ALL: Limit = Limit::new("login_alerts_day", 0, 24 * 60 * 60);

pub(super) fn account_closed() -> Error {
    forbidden("account_closed", "this account is closed")
}

fn wrong_login() -> Error {
    Error::new(StatusCode::UNAUTHORIZED, "wrong_login", "wrong email or password")
}

#[derive(Deserialize)]
pub(super) struct Login {
    email: String,
    password: String,
}

pub(super) async fn login(
    State(app): State<App>,
    ip: ClientIp,
    jar: CookieJar,
    headers: HeaderMap,
    http::Json(sent): http::Json<Login>,
) -> Result<(CookieJar, Json<Value>)> {
    let email = clean_email(&sent.email);
    // Counted for each account and address, so guessing from elsewhere does not lock the owner out.
    let attempt = format!("{email}:{}", ip.0);
    WRONG_LOGIN.allow(&app.cache, &attempt).await?;
    let user = sqlx::query!(
        r#"SELECT user_id, password, closed_at IS NOT NULL AS "closed!", delete_after IS NOT NULL AS "leaving!"
        FROM users WHERE email = $1"#,
        email
    )
    .fetch_optional(&app.write)
    .await?;
    let fits = match &user {
        Some(user) => session::password_fits(&sent.password, &user.password).await?,
        None => false,
    };
    let Some(user) = user.filter(|_| fits) else {
        return Err(wrong_login());
    };
    WRONG_LOGIN.take_back(&app.cache, &attempt).await;
    if user.closed {
        return Err(account_closed());
    }
    if user.leaving && !keep_account::keep(&app, user.user_id).await? {
        return Err(wrong_login()); // the job is deleting it right now
    }
    let (jar, token) = open_session(&app, jar, user.user_id).await?;
    let device = headers.get(header::USER_AGENT).and_then(|device| device.to_str().ok()).unwrap_or_default();
    alert(&app, &email, device, &ip.0).await;
    // "kept" says that this login stopped the deletion of the account.
    Ok((jar, Json(json!({ "access_token": token, "kept": user.leaving }))))
}

/// Tells the owner about a sign-in. Once a day for the same device and address, and five a day in all,
/// because the one who signs in writes the name of the device.
async fn alert(app: &App, email: &str, device: &str, ip: &str) {
    let device = if device.trim().is_empty() { "Unknown device" } else { device };
    let key = format!("login_alert:{}", hex::encode(Sha256::digest(format!("{email}|{device}|{ip}"))));
    if matches!(app.cache.set_new(&key, &1, DAY).await, Ok(false)) || ALERTS.allow(&app.cache, email).await.is_err() {
        return;
    }
    // One mailbox sends everything. These must not use up what the codes need.
    let of_all = Limit { most: (app.config.codes_per_day / 10).max(1), ..ALERTS_OF_ALL };
    if of_all.allow(&app.cache, "all").await.is_err() {
        return;
    }
    if app.mail.login_alert(email, device, ip).await.is_err() {
        tracing::error!("the email about a sign-in is not sent");
    }
}
