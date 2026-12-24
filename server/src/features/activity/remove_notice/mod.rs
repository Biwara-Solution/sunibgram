use crate::{
    app::App,
    platform::{
        error::{Result, not_found},
        http::{Me, Path},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};

pub(super) async fn remove(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let gone = sqlx::query!("DELETE FROM notifications WHERE id = $1 AND recipient_user_id = $2", id, me.id)
        .execute(&app.write)
        .await?;
    if gone.rows_affected() == 0 {
        return Err(not_found("notice_not_found", "notification not found"));
    }
    Ok(Json(json!({ "message": "notification deleted successfully" })))
}
