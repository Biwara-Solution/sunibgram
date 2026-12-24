//! Messages: chats between two people and groups, their messages, sharing a post into a chat, and the
//! WebSocket that carries live events.

use axum::{Json, Router};
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;

use crate::{
    app::App,
    core::error::{Error, Result, forbidden, invalid},
    core::text,
    people::stays,
};

mod chats;
mod crypto;
pub mod demo;
mod rooms;
mod share;
pub mod socket;

const MESSAGE_MOST: usize = 5000;

pub fn routes(app: &App) -> Router<App> {
    Router::new().merge(rooms::routes()).merge(chats::routes(app)).merge(share::routes())
}

fn done(message: &str) -> Result<Json<Value>> {
    Ok(Json(json!({ "message": message })))
}

/// A message without the spaces around it.
fn check_text(message: &str) -> Result<&str> {
    let message = message.trim();
    if text::length(message) > MESSAGE_MOST {
        return Err(invalid("message_too_long", format!("message must be {MESSAGE_MOST} characters or less")));
    }
    Ok(message)
}

/// SQL that is true when the viewer `$1` and the person in this column blocked one or the other.
fn blocked(person: &str) -> String {
    format!(
        "EXISTS (SELECT 1 FROM user_blocks b WHERE (b.blocker_id, b.blocked_id) IN (($1, {person}), ({person}, $1)))"
    )
}

/// What a member of a room may do there.
struct Seat {
    group: bool,
    key: [u8; 32],
    /// Only for two people: one blocked the other, or the other is leaving or gone. Nothing can be sent.
    blocked: bool,
}

impl Seat {
    fn may_write(&self) -> Result<()> {
        if self.blocked {
            return Err(crate::people::is_blocked());
        }
        Ok(())
    }

    fn a_group(&self) -> Result<()> {
        if !self.group {
            return Err(invalid("not_a_group", "room is not a group"));
        }
        Ok(())
    }
}

fn not_a_member() -> Error {
    forbidden("not_a_member", "forbidden")
}

/// Refused when `me` is not in the room.
async fn seat(app: &App, me: i64, room: i64) -> Result<Seat> {
    let sql = format!(
        "SELECT r.type = 'group' AS is_group, r.encrypted_key, r.type = 'private' AND NOT EXISTS (
            SELECT 1 FROM chat_room_members o
            WHERE o.room_id = r.room_id AND o.user_id <> $1 AND {} AND NOT {}) AS blocked
        FROM chat_room_members m JOIN chat_rooms r ON r.room_id = m.room_id
        WHERE m.user_id = $1 AND m.room_id = $2",
        stays("o.user_id"),
        blocked("o.user_id")
    );
    let (group, key, blocked): (bool, String, bool) = sqlx::query_as(AssertSqlSafe(sql))
        .bind(me)
        .bind(room)
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(not_a_member)?;
    Ok(Seat { group, key: crypto::room_key(&app.config.chat_master_key, &key)?, blocked })
}

async fn members(app: &App, room: i64) -> Result<Vec<i64>> {
    Ok(sqlx::query_scalar!("SELECT user_id FROM chat_room_members WHERE room_id = $1", room)
        .fetch_all(&app.write)
        .await?)
}

/// Sends a live event to everyone in the room. The change is saved already, so a failure is only logged.
async fn tell(app: &App, room: i64, event: &str, data: Value) {
    if let Ok(people) = members(app, room).await {
        app.live.send(&people, event, data).await;
    }
}
