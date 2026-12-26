use super::crypto;
use crate::{
    app::App,
    platform::{
        error::{Error, Result, forbidden, invalid, not_found},
        text,
    },
};
use serde_json::{Value, json};
use sqlx::PgConnection;

pub(super) const EMOJI_MOST: usize = 32;

pub(super) fn message_not_found() -> Error {
    not_found("message_not_found", "chat not found")
}

pub(super) fn not_yours() -> Error {
    forbidden("not_sender", "forbidden")
}

/// The words of a stored message. None when they cannot be read, which is in the log.
pub fn read_text(key: &[u8; 32], sealed: &str) -> Option<String> {
    crypto::open(key, sealed).ok().and_then(|plain| String::from_utf8(plain).ok())
}

/// Everything that a person wrote, in words, for a copy of their data.
pub async fn written_by(app: &App, user: i64) -> Result<Vec<Value>> {
    let rows = sqlx::query!(
        "SELECT c.chat_id, c.room_id, c.message, c.gif_url, c.shared_thread_id, c.created_at, r.encrypted_key
        FROM chats c JOIN chat_rooms r ON r.room_id = c.room_id
        WHERE c.sender_id = $1 AND c.deleted_at IS NULL ORDER BY c.chat_id",
        user
    )
    .fetch_all(&app.write)
    .await?;
    rows.into_iter()
        .map(|row| {
            let key = crypto::room_key(&app.config.chat_master_key, &row.encrypted_key)?;
            Ok(json!({
                "chat_id": row.chat_id,
                "room_id": row.room_id,
                "message": row.message.and_then(|sealed| read_text(&key, &sealed)),
                "gif_url": row.gif_url,
                "shared_post": row.shared_thread_id,
                "created_at": row.created_at,
            }))
        })
        .collect()
}

/// After new messages: their rooms move to the top of the list, and the sender has read them.
pub async fn sent(change: &mut PgConnection, sender: i64, rooms: &[i64], chats: &[i64]) -> Result<()> {
    sqlx::query!("UPDATE chat_rooms SET updated_at = now() WHERE room_id = ANY($1)", rooms)
        .execute(&mut *change)
        .await?;
    sqlx::query!(
        "UPDATE chat_room_members m SET last_read_chat_id = GREATEST(m.last_read_chat_id, sent.chat)
        FROM unnest($1::bigint[], $2::bigint[]) AS sent (room, chat)
        WHERE m.room_id = sent.room AND m.user_id = $3",
        rooms,
        chats,
        sender
    )
    .execute(&mut *change)
    .await?;
    Ok(())
}

/// The room and sender of a message that was not taken back.
pub(super) async fn find(app: &App, chat: i64) -> Result<(i64, i64)> {
    let found = sqlx::query!("SELECT room_id, sender_id FROM chats WHERE chat_id = $1 AND deleted_at IS NULL", chat)
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(message_not_found)?;
    Ok((found.room_id, found.sender_id))
}

const MESSAGE_MOST: usize = 5000;

/// A message without the spaces around it.
pub(super) fn check_text(message: &str) -> Result<&str> {
    let message = message.trim();
    if text::length(message) > MESSAGE_MOST {
        return Err(invalid("message_too_long", format!("message must be {MESSAGE_MOST} characters or less")));
    }
    Ok(message)
}
