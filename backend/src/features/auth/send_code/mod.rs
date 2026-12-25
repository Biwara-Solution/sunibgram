use super::{
    account::has_email,
    code::{Kind, hash, used_up},
    rules::{check_email, clean_email, email_taken},
};
use crate::{
    app::App,
    platform::{
        error::{Error, Result, not_found},
        http::{self, ClientIp},
        limits::Limit,
        mail::CODE_LASTS,
    },
};
use axum::{Json, extract::State};
use chrono::Utc;
use rand::RngExt;
use serde::Deserialize;
use serde_json::{Value, json};

/// Fewer than other limits, because all codes of a day come from one mailbox.
const SENT_TO_ADDRESS: Limit = Limit::new("verification_send_ip", 400, 60 * 60);

const DAY: u64 = 24 * 60 * 60;

const SENT: Limit = Limit::new("verification_send", 3, 10 * 60);

fn full(_: &Error) {
    tracing::error!("no more codes today");
}

#[derive(Deserialize)]
pub(super) struct Send {
    email: String,
    r#type: Kind,
}

pub(super) async fn send(
    State(app): State<App>,
    ip: ClientIp,
    http::Json(sent): http::Json<Send>,
) -> Result<Json<Value>> {
    SENT_TO_ADDRESS.allow(&app.cache, &ip.0).await?;
    let (email, kind) = (clean_email(&sent.email), sent.r#type);
    check_email(&email)?;
    match (kind, has_email(&app, &email).await?) {
        (Kind::Register, true) => return Err(email_taken()),
        (Kind::ForgotPassword | Kind::ChangePassword, false) => {
            return Err(not_found("email_not_found", "email not found"));
        }
        _ => {}
    }
    SENT.allow(&app.cache, format!("{}:{email}", kind.name())).await?;
    // The mailbox sends only so many a day. One address gets at most half of them, and new accounts leave a
    // sixth, so that whoever invents addresses cannot keep the others from a new password.
    let most = app.config.codes_per_day;
    Limit::new("verification_day_ip", (most / 2).max(1), DAY).allow(&app.cache, &ip.0).await?;
    if kind == Kind::Register {
        Limit::new("verification_day_new", most - most / 6, DAY).allow(&app.cache, "all").await.inspect_err(full)?;
    }
    Limit::new("verification_day", most, DAY).allow(&app.cache, "all").await.inspect_err(full)?;
    let code = format!("{:06}", rand::rng().random_range(0..1_000_000));
    let mut change = app.write.begin().await?;
    used_up(&mut change, &email, kind).await?;
    sqlx::query!(
        "INSERT INTO verification_codes (email, code, type, expires_at) VALUES ($1, $2, $3, $4)",
        email,
        hash(&app, &code),
        kind.name(),
        Utc::now() + CODE_LASTS
    )
    .execute(&mut *change)
    .await?;
    change.commit().await?;
    match kind {
        Kind::Register => app.mail.register_code(&email, &code).await?,
        Kind::ForgotPassword => app.mail.reset_code(&email, &code).await?,
        Kind::ChangePassword => app.mail.change_code(&email, &code).await?,
    }
    Ok(Json(json!({ "message": "verification code sent" })))
}
