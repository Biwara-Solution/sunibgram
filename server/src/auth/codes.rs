//! Codes sent by email. A code proves that somebody can read the mailbox: when they sign up, forgot their
//! password or change it.

use axum::{Json, Router, extract::State, routing::post};
use chrono::Utc;
use hmac::{Hmac, KeyInit, Mac};
use rand::RngExt;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::Sha256;
use sqlx::PgConnection;

use super::{check_email, clean_email, email_taken, has_email};
use crate::{
    app::App,
    core::{
        error::{Error, Result, invalid, not_found},
        http::{self, ClientIp},
        limits::Limit,
        mail::CODE_LASTS,
    },
};

/// Fewer than other limits, because all codes of a day come from one mailbox.
const SENT_TO_ADDRESS: Limit = Limit::new("verification_send_ip", 400, 60 * 60);
const TRIED_FROM_ADDRESS: Limit = Limit::new("verification_ip", 1000, 10 * 60);
const SENT: Limit = Limit::new("verification_send", 3, 10 * 60);
const TRIED: Limit = Limit::new("verification_verify", 3, 10 * 60);
pub const WRONG: Limit = Limit::new("code_fail", 5, 10 * 60);

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Kind {
    Register,
    ForgotPassword,
    ChangePassword,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Register => "REGISTER",
            Self::ForgotPassword => "FORGOT_PASSWORD",
            Self::ChangePassword => "CHANGE_PASSWORD",
        }
    }
}

pub fn routes() -> Router<App> {
    Router::new().route("/verification/send", post(send)).route("/verification/verify", post(verify))
}

fn mac(app: &App, code: &str) -> Hmac<Sha256> {
    let mut mac = Hmac::<Sha256>::new_from_slice(app.config.otp_secret.as_bytes()).expect("a key of any length");
    mac.update(code.as_bytes());
    mac
}

/// A code has only six digits, so a plain hash of it could be looked up in a list of all codes.
fn hash(app: &App, code: &str) -> String {
    hex::encode(mac(app, code).finalize().into_bytes())
}

fn fits(app: &App, code: &str, hash: &str) -> bool {
    hex::decode(hash).is_ok_and(|hash| mac(app, code).verify_slice(&hash).is_ok())
}

fn wrong_code() -> Error {
    invalid("wrong_code", "invalid code")
}

#[derive(Deserialize)]
struct Send {
    email: String,
    r#type: Kind,
}

async fn send(State(app): State<App>, ip: ClientIp, http::Json(sent): http::Json<Send>) -> Result<Json<Value>> {
    SENT_TO_ADDRESS.allow(&app.cache, ip.0).await?;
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
    // All codes together, so that one visitor cannot use up the mailbox.
    if let Err(full) =
        Limit::new("verification_day", app.config.codes_per_day, 24 * 60 * 60).allow(&app.cache, "all").await
    {
        tracing::error!("no more codes today");
        return Err(full);
    }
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

#[derive(Deserialize)]
struct Verify {
    email: String,
    code: String,
    r#type: Kind,
}

async fn verify(State(app): State<App>, ip: ClientIp, http::Json(sent): http::Json<Verify>) -> Result<Json<Value>> {
    TRIED_FROM_ADDRESS.allow(&app.cache, ip.0).await?;
    let (email, kind) = (clean_email(&sent.email), sent.r#type);
    TRIED.allow(&app.cache, format!("{}:{email}", kind.name())).await?;
    let code = sqlx::query!(
        "SELECT id, code, expires_at FROM verification_codes WHERE email = $1 AND type = $2 AND NOT used
        ORDER BY created_at DESC LIMIT 1",
        email,
        kind.name()
    )
    .fetch_optional(&app.write)
    .await?
    .ok_or_else(|| invalid("code_expired", "invalid or expired code"))?;
    if code.expires_at < Utc::now() {
        return Err(invalid("code_expired", "code has expired"));
    }
    if !fits(&app, sent.code.trim(), &code.code) {
        return Err(wrong_code());
    }
    sqlx::query!("UPDATE verification_codes SET used = true WHERE id = $1", code.id).execute(&app.write).await?;
    Ok(Json(json!({ "message": "email verified successfully" })))
}

/// The hash of the code that this person verified a moment ago.
pub async fn verified(app: &App, email: &str, kind: Kind) -> Result<String> {
    sqlx::query_scalar!(
        "SELECT code FROM verification_codes WHERE email = $1 AND type = $2 AND used AND expires_at > now()
        ORDER BY created_at DESC LIMIT 1",
        email,
        kind.name()
    )
    .fetch_optional(&app.write)
    .await?
    .ok_or_else(|| invalid("code_not_verified", "otp not verified or expired, please verify your otp first"))
}

/// Asks for the verified code again. Knowing only the email of someone who just verified theirs is not
/// enough to act in their place.
pub async fn confirm(app: &App, email: &str, code: &str, kind: Kind) -> Result<()> {
    let attempt = format!("{}:{email}", kind.name());
    WRONG.check(&app.cache, &attempt).await?;
    if !fits(app, code.trim(), &verified(app, email, kind).await?) {
        WRONG.failed(&app.cache, &attempt).await;
        return Err(wrong_code());
    }
    Ok(())
}

pub async fn used_up(db: &mut PgConnection, email: &str, kind: Kind) -> Result<()> {
    sqlx::query!("DELETE FROM verification_codes WHERE email = $1 AND type = $2", email, kind.name())
        .execute(db)
        .await?;
    Ok(())
}

/// Codes stay for a week, so a question about an email can be answered.
pub async fn delete_old(app: App) -> Result<()> {
    sqlx::query!("DELETE FROM verification_codes WHERE expires_at < now() - interval '7 days'")
        .execute(&app.write)
        .await?;
    Ok(())
}
