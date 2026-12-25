use crate::{app::App, platform::error::Result};
use axum::{Json, extract::State};
use serde_json::{Value, json};

/// Sign-ins, limits and waiting emails exist only in Redis, so they stay.
const KEPT: &[&str] = &["session:", "refresh:", "ratelimit:", "email:"];

pub(super) async fn clear_cache(State(app): State<App>) -> Result<Json<Value>> {
    app.cache.clear_except(KEPT).await?;
    Ok(Json(json!({ "message": "cache cleared successfully" })))
}
