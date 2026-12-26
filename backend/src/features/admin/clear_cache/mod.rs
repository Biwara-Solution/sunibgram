use crate::{app::App, platform::error::Result};
use axum::{Json, extract::State};
use serde_json::{Value, json};

/// These exist only in Redis: sign-ins, limits, waiting emails, answers of requests that may come again, and which
/// sign-ins were told. The marks keep old copies away.
const KEPT: &[&str] = &["session:", "refresh:", "ratelimit:", "email:", "once:", "login_alert:", "mark:"];

pub(super) async fn clear_cache(State(app): State<App>) -> Result<Json<Value>> {
    app.cache.clear_except(KEPT).await?;
    Ok(Json(json!({ "message": "cache cleared successfully" })))
}
