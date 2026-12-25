use super::{
    message::{find, message_not_found, not_yours},
    seat::tell,
};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};

/// The row stays, so a conversation still makes sense, and nothing of what was in it. Also someone who is
/// no longer in the room can take their words back.
pub(super) async fn unsend(State(app): State<App>, me: Me, Path(chat): Path<i64>) -> Result<Json<Value>> {
    let (room, sender) = find(&app, chat).await?;
    if sender != me.id {
        return Err(not_yours());
    }
    let mut change = app.write.begin().await?;
    let gone = sqlx::query!(
        "UPDATE chats SET deleted_at = now(), message = NULL, gif_url = NULL, shared_thread_id = NULL
        WHERE chat_id = $1 AND deleted_at IS NULL",
        chat
    )
    .execute(&mut *change)
    .await?;
    if gone.rows_affected() == 0 {
        return Err(message_not_found());
    }
    sqlx::query!("DELETE FROM chat_media WHERE chat_id = $1", chat).execute(&mut *change).await?;
    sqlx::query!("DELETE FROM chat_reactions WHERE chat_id = $1", chat).execute(&mut *change).await?;
    change.commit().await?;
    let news = json!({ "chat_id": chat, "room_id": room, "sender_id": sender, "deleted_by": me.id });
    tell(&app, room, "message:deleted", news).await;
    done("chat unsent successfully")
}
