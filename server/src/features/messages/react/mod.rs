use super::{
    message::{EMOJI_MOST, find},
    seat::{seat, tell},
};
use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::{Json as Body, Me, Path, done},
        text,
    },
};
use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;
use serde_json::{Value, json};

fn check_emoji(emoji: &str) -> Result<&str> {
    let emoji = emoji.trim();
    if emoji.is_empty() {
        return Err(invalid("emoji_required", "emoji is required"));
    }
    if text::length(emoji) > EMOJI_MOST {
        return Err(invalid("emoji_too_long", format!("emoji must be {EMOJI_MOST} characters or less")));
    }
    Ok(emoji)
}

/// The room of a message that the viewer may react to.
async fn may_react(app: &App, me: i64, chat: i64) -> Result<i64> {
    let (room, _) = find(app, chat).await?;
    seat(app, me, room).await?.may_write()?;
    Ok(room)
}

#[derive(Deserialize)]
pub(super) struct Emoji {
    #[serde(default)]
    emoji: String,
}

pub(super) async fn react(
    State(app): State<App>,
    me: Me,
    Path(chat): Path<i64>,
    Body(new): Body<Emoji>,
) -> Result<(StatusCode, Json<Value>)> {
    let emoji = check_emoji(&new.emoji)?;
    let room = may_react(&app, me.id, chat).await?;
    // The lock keeps a message that is being taken back from getting a reaction afterwards.
    let made = sqlx::query!(
        "INSERT INTO chat_reactions (chat_id, user_id, emoji)
        SELECT chat_id, $2::bigint, $3::text FROM chats WHERE chat_id = $1 AND deleted_at IS NULL FOR SHARE
        ON CONFLICT DO NOTHING",
        chat,
        me.id,
        emoji
    )
    .execute(&app.write)
    .await?;
    if made.rows_affected() > 0 {
        let news = json!({ "chat_id": chat, "room_id": room, "user_id": me.id, "emoji": emoji });
        tell(&app, room, "message:reaction:added", news).await;
    }
    Ok((StatusCode::CREATED, Json(json!({ "message": "reaction added successfully" }))))
}

pub(super) async fn unreact(
    State(app): State<App>,
    me: Me,
    Path((chat, emoji)): Path<(i64, String)>,
) -> Result<Json<Value>> {
    let emoji = check_emoji(&emoji)?;
    let room = may_react(&app, me.id, chat).await?;
    let gone = sqlx::query!(
        "DELETE FROM chat_reactions WHERE chat_id = $1 AND user_id = $2 AND emoji = $3",
        chat,
        me.id,
        emoji
    )
    .execute(&app.write)
    .await?;
    if gone.rows_affected() > 0 {
        let news = json!({ "chat_id": chat, "room_id": room, "user_id": me.id, "emoji": emoji });
        tell(&app, room, "message:reaction:removed", news).await;
    }
    done("reaction removed successfully")
}
