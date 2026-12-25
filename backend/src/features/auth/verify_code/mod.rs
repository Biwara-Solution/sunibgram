use super::{
    code::{Kind, fits, wrong_code},
    rules::clean_email,
};
use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::{self, ClientIp},
        limits::Limit,
    },
};
use axum::{Json, extract::State};
use chrono::Utc;
use serde::Deserialize;
use serde_json::{Value, json};

const TRIED_FROM_ADDRESS: Limit = Limit::new("verification_ip", 1000, 10 * 60);

const TRIED: Limit = Limit::new("verification_verify", 3, 10 * 60);

#[derive(Deserialize)]
pub(super) struct Verify {
    email: String,
    code: String,
    r#type: Kind,
}

pub(super) async fn verify(
    State(app): State<App>,
    ip: ClientIp,
    http::Json(sent): http::Json<Verify>,
) -> Result<Json<Value>> {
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
