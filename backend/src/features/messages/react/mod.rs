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

/// Different reactions of one person on one message.
const REACTIONS_MOST: i64 = 6;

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
    let mut change = app.write.begin().await?;
    // The lock keeps a message that is being taken back from getting a reaction afterwards. Two reactions at the
    // same moment wait for each other, so both are counted.
    sqlx::query!("SELECT chat_id FROM chats WHERE chat_id = $1 FOR NO KEY UPDATE", chat)
        .fetch_optional(&mut *change)
        .await?;
    let made = sqlx::query!(
        "INSERT INTO chat_reactions (chat_id, user_id, emoji)
        SELECT chat_id, $2::bigint, $3::text FROM chats WHERE chat_id = $1 AND deleted_at IS NULL
            AND (SELECT count(*) FROM chat_reactions r WHERE r.chat_id = $1 AND r.user_id = $2 AND r.emoji <> $3) < $4
        ON CONFLICT DO NOTHING",
        chat,
        me.id,
        emoji,
        REACTIONS_MOST
    )
    .execute(&mut *change)
    .await?;
    change.commit().await?;
    if made.rows_affected() > 0 {
        let news = json!({ "chat_id": chat, "room_id": room, "user_id": me.id, "emoji": emoji });
        tell(&app, room, "message:reaction:added", news).await;
    } else {
        let others = sqlx::query_scalar!(
            r#"SELECT count(*) AS "others!" FROM chat_reactions WHERE chat_id = $1 AND user_id = $2 AND emoji <> $3"#,
            chat,
            me.id,
            emoji
        );
        if others.fetch_one(&app.write).await? >= REACTIONS_MOST {
            return Err(invalid("too_many_reactions", format!("up to {REACTIONS_MOST} reactions on one message")));
        }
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
