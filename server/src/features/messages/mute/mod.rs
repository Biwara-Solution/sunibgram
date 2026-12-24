use super::seat::not_a_member;
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Path},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};

pub(super) async fn mute(State(app): State<App>, me: Me, Path(room): Path<i64>) -> Result<Json<Value>> {
    let muted = sqlx::query_scalar!(
        "UPDATE chat_room_members SET is_muted = NOT is_muted WHERE room_id = $1 AND user_id = $2 RETURNING is_muted",
        room,
        me.id
    )
    .fetch_optional(&app.write)
    .await?
    .ok_or_else(not_a_member)?;
    Ok(Json(json!({ "is_muted": muted })))
}
