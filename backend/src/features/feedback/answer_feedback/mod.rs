use super::rules::check_status;
use crate::{
    app::App,
    platform::{
        error::{Result, not_found},
        http::{Json as Body, Path},
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(Deserialize)]
pub(super) struct Status {
    #[serde(default)]
    status: String,
}

pub(super) async fn set_status(
    State(app): State<App>,
    Path(id): Path<Uuid>,
    Body(sent): Body<Status>,
) -> Result<Json<Value>> {
    check_status(&sent.status)?;
    let changed = sqlx::query!("UPDATE feedbacks SET status = $2, updated_at = now() WHERE id = $1", id, sent.status)
        .execute(&app.write)
        .await?;
    if changed.rows_affected() == 0 {
        return Err(not_found("feedback_not_found", "feedback not found"));
    }
    Ok(Json(json!({ "message": "feedback status updated successfully" })))
}
