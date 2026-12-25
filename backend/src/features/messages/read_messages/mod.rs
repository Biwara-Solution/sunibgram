use super::{
    list_messages::read_up_to,
    seat::{seat, tell},
};
use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::{Json as Body, Me},
        text,
    },
};
use axum::{extract::State, http::StatusCode};
use chrono::Utc;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub(super) struct Read {
    #[serde(default)]
    room_id: i64,
    #[serde(default)]
    chat_id: i64,
}

pub(super) async fn mark_read(State(app): State<App>, me: Me, Body(read): Body<Read>) -> Result<StatusCode> {
    let Read { room_id: room, chat_id: chat } = read;
    if room <= 0 || chat <= 0 {
        return Err(invalid("bad_request", "invalid request body"));
    }
    // No read receipts to someone in a block.
    seat(&app, me.id, room).await?.may_write()?;
    let (before, _) = read_up_to(&app, me.id, room).await?;
    let moved = sqlx::query!(
        "UPDATE chat_room_members SET last_read_chat_id = $3, last_read_at = now()
        WHERE room_id = $1 AND user_id = $2 AND last_read_chat_id < $3
            AND EXISTS (SELECT 1 FROM chats WHERE chat_id = $3 AND room_id = $1)",
        room,
        me.id,
        chat
    )
    .execute(&app.write)
    .await?;
    if moved.rows_affected() > 0 {
        let (up_to, _) = read_up_to(&app, me.id, room).await?;
        let news = json!({ "room_id": room, "read_by": me.id, "read_up_to": up_to, "read_at": text::time(Utc::now()) });
        if up_to != before {
            tell(&app, room, "message:read", news).await;
        } else {
            // Only for the other devices of the reader. In a group it is no news for the rest.
            app.live.send(&[me.id], "message:read", news).await;
        }
    }
    Ok(StatusCode::NO_CONTENT)
}
