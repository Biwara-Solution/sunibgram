use super::event::access;
use crate::{
    app::App,
    platform::{
        error::{Result, forbidden, invalid},
        http::{Json as Body, Me, Path},
        text,
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;
use serde_json::{Value, json};

const EMOJI_MOST: usize = 16;

#[derive(Deserialize)]
pub(super) struct Emoji {
    #[serde(default)]
    emoji: String,
}

fn check_emoji(emoji: &str) -> Result<&str> {
    let emoji = emoji.trim();
    if emoji.is_empty() {
        return Err(invalid("emoji_required", "emoji is required"));
    }
    if text::length(emoji) > EMOJI_MOST {
        return Err(invalid("emoji_invalid", "emoji is invalid"));
    }
    Ok(emoji)
}

/// One reaction for each person. The same emoji again takes it back.
pub(super) async fn react(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Body(sent): Body<Emoji>,
) -> Result<Json<Value>> {
    let emoji = check_emoji(&sent.emoji)?;
    if !access(&app, id, me.id).await?.sees {
        return Err(forbidden("event_hidden", "forbidden: you cannot react to this event"));
    }
    let taken = sqlx::query!(
        "DELETE FROM community_event_reactions WHERE community_event_id = $1 AND user_id = $2 AND emoji = $3",
        id,
        me.id,
        emoji
    )
    .execute(&app.write)
    .await?;
    if taken.rows_affected() > 0 {
        return Ok(Json(json!({ "my_reaction": "" })));
    }
    sqlx::query!(
        "INSERT INTO community_event_reactions (community_event_id, user_id, emoji) VALUES ($1, $2, $3)
        ON CONFLICT (community_event_id, user_id) DO UPDATE SET emoji = EXCLUDED.emoji",
        id,
        me.id,
        emoji
    )
    .execute(&app.write)
    .await?;
    Ok(Json(json!({ "my_reaction": emoji })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_emoji_is_short() {
        assert_eq!(check_emoji(" 👍 ").unwrap(), "👍");
        assert!(check_emoji("").is_err());
        assert!(check_emoji(&"a".repeat(17)).is_err());
    }
}
