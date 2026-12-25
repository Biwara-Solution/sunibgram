use super::{
    crypto,
    message::{check_text, find, message_not_found, not_yours},
    seat::{seat, tell},
};
use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::{Json as Body, Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
pub(super) struct Edited {
    #[serde(default)]
    message: String,
}

pub(super) async fn edit(
    State(app): State<App>,
    me: Me,
    Path(chat): Path<i64>,
    Body(new): Body<Edited>,
) -> Result<Json<Value>> {
    let message = check_text(&new.message)?;
    if message.is_empty() {
        return Err(invalid("message_empty", "message must not be empty"));
    }
    let (room, sender) = find(&app, chat).await?;
    if sender != me.id {
        return Err(not_yours());
    }
    // Someone who left, was removed or is blocked must not reach the others through an old message.
    let seat = seat(&app, me.id, room).await?;
    seat.may_write()?;
    let changed = sqlx::query!(
        "UPDATE chats SET message = $2, edited_at = now() WHERE chat_id = $1 AND deleted_at IS NULL",
        chat,
        crypto::seal(&seat.key, message.as_bytes())?
    )
    .execute(&app.write)
    .await?;
    if changed.rows_affected() == 0 {
        return Err(message_not_found());
    }
    let news = json!({ "chat_id": chat, "room_id": room, "sender_id": sender, "message": message, "is_edited": true });
    tell(&app, room, "message:edited", news).await;
    done("chat updated successfully")
}
