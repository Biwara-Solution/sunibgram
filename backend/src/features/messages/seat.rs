use super::crypto;
use crate::{
    app::App,
    features::people::{self, privacy::stays},
    platform::error::{Error, Result, forbidden, invalid},
};
use serde_json::Value;
use sqlx::AssertSqlSafe;

/// SQL that is true when the viewer `$1` and the person in this column blocked one or the other.
pub(super) fn blocked(person: &str) -> String {
    format!(
        "EXISTS (SELECT 1 FROM user_blocks b WHERE (b.blocker_id, b.blocked_id) IN (($1, {person}), ({person}, $1)))"
    )
}

/// What a member of a room may do there.
pub(super) struct Seat {
    pub(super) group: bool,
    pub(super) key: [u8; 32],
    /// Only for two people: one blocked the other, or the other is leaving or gone. Nothing can be sent.
    pub(super) blocked: bool,
}

impl Seat {
    pub(super) fn may_write(&self) -> Result<()> {
        if self.blocked {
            return Err(people::is_blocked());
        }
        Ok(())
    }

    pub(super) fn a_group(&self) -> Result<()> {
        if !self.group {
            return Err(invalid("not_a_group", "room is not a group"));
        }
        Ok(())
    }
}

pub(super) fn not_a_member() -> Error {
    forbidden("not_a_member", "forbidden")
}

/// Refused when `me` is not in the room.
pub(super) async fn seat(app: &App, me: i64, room: i64) -> Result<Seat> {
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

pub(super) async fn members(app: &App, room: i64) -> Result<Vec<i64>> {
    Ok(sqlx::query_scalar!("SELECT user_id FROM chat_room_members WHERE room_id = $1", room)
        .fetch_all(&app.write)
        .await?)
}

/// Sends a live event to everyone in the room. The change is saved already, so a failure is only logged.
pub(super) async fn tell(app: &App, room: i64, event: &str, data: Value) {
    if let Ok(people) = members(app, room).await {
        app.live.send(&people, event, data).await;
    }
}
