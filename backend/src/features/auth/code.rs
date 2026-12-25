use crate::{
    app::App,
    platform::{
        error::{Error, Result, invalid},
        limits::Limit,
    },
};
use hmac::{Hmac, KeyInit, Mac};
use serde::Deserialize;
use sha2::Sha256;
use sqlx::PgConnection;

pub const WRONG: Limit = Limit::new("code_fail", 5, 10 * 60);

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Kind {
    Register,
    ForgotPassword,
    ChangePassword,
}

impl Kind {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Register => "REGISTER",
            Self::ForgotPassword => "FORGOT_PASSWORD",
            Self::ChangePassword => "CHANGE_PASSWORD",
        }
    }
}

fn mac(app: &App, code: &str) -> Hmac<Sha256> {
    let mut mac = Hmac::<Sha256>::new_from_slice(app.config.otp_secret.as_bytes()).expect("a key of any length");
    mac.update(code.as_bytes());
    mac
}

/// A code has only six digits, so a plain hash of it could be looked up in a list of all codes.
pub(super) fn hash(app: &App, code: &str) -> String {
    hex::encode(mac(app, code).finalize().into_bytes())
}

pub(super) fn fits(app: &App, code: &str, hash: &str) -> bool {
    hex::decode(hash).is_ok_and(|hash| mac(app, code).verify_slice(&hash).is_ok())
}

pub(super) fn wrong_code() -> Error {
    invalid("wrong_code", "invalid code")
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
    WRONG.allow(&app.cache, &attempt).await?;
    if !fits(app, code.trim(), &verified(app, email, kind).await?) {
        return Err(wrong_code());
    }
    WRONG.take_back(&app.cache, &attempt).await;
    Ok(())
}

pub async fn used_up(db: &mut PgConnection, email: &str, kind: Kind) -> Result<()> {
    sqlx::query!("DELETE FROM verification_codes WHERE email = $1 AND type = $2", email, kind.name())
        .execute(db)
        .await?;
    Ok(())
}
