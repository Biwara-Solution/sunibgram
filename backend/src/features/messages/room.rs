use super::seat::{Seat, seat, tell};
use crate::{
    app::App,
    features::people::{self, privacy::stays},
    platform::{
        error::{Error, Result, forbidden, invalid, not_found},
        text,
    },
};
use serde_json::json;
use sqlx::{AssertSqlSafe, PgConnection};

pub(super) const MEMBERS_MOST: usize = 100;

const NAME_MOST: usize = 100;

const DESCRIPTION_MOST: usize = 500;

pub(super) fn room_not_found() -> Error {
    not_found("room_not_found", "chat room not found")
}

pub(super) fn group_full() -> Error {
    invalid("group_full", "group is full")
}

pub(super) fn target_not_found() -> Error {
    not_found("user_not_found", "target user not found")
}

pub(super) async fn room_changed(app: &App, room: i64) {
    tell(app, room, "room:changed", json!({ "room_id": room })).await;
}

/// Those of `ids` whose account exists and stays.
pub async fn existing(app: &App, ids: &[i64]) -> Result<Vec<i64>> {
    Ok(sqlx::query_scalar!("SELECT user_id FROM users WHERE user_id = ANY($1) AND delete_after IS NULL", ids)
        .fetch_all(&app.read)
        .await?)
}

/// The name and description of a group, without the spaces around them.
pub(super) fn check_group<'a>(name: &'a str, description: &'a str) -> Result<(&'a str, Option<&'a str>)> {
    let (name, description) = (name.trim(), description.trim());
    if name.is_empty() {
        return Err(invalid("name_required", "name is required"));
    }
    if text::length(name) > NAME_MOST {
        return Err(invalid("name_too_long", format!("name must be {NAME_MOST} characters or less")));
    }
    if text::length(description) > DESCRIPTION_MOST {
        return Err(invalid(
            "description_too_long",
            format!("description must be {DESCRIPTION_MOST} characters or less"),
        ));
    }
    Ok((name, Some(description).filter(|description| !description.is_empty())))
}

/// The ids once each.
pub(super) fn without_doubles(mut ids: Vec<i64>) -> Vec<i64> {
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// Refuses accounts that are gone, and anyone in a block with the person who adds them.
pub(super) async fn check_new_members(app: &App, me: i64, people: &[i64]) -> Result<()> {
    if existing(app, people).await?.len() != people.len() {
        return Err(target_not_found());
    }
    if !people::blocked_among(app, me, people).await?.is_empty() {
        return Err(people::is_blocked());
    }
    Ok(())
}

/// Locks a group before its members change. Rooms are locked before their members everywhere.
pub(super) async fn lock(change: &mut PgConnection, room: i64) -> Result<i32> {
    sqlx::query_scalar!("SELECT member_count FROM chat_rooms WHERE room_id = $1 FOR NO KEY UPDATE", room)
        .fetch_optional(change)
        .await?
        .ok_or_else(room_not_found)
}

pub(super) async fn group_seat(app: &App, me: i64, room: i64) -> Result<Seat> {
    let seat = seat(app, me, room).await?;
    seat.a_group()?;
    Ok(seat)
}

/// Takes someone out of a group, and the group goes too when nobody is left.
pub(super) async fn take_out(app: &App, room: i64, person: i64) -> Result<()> {
    let mut change = app.write.begin().await?;
    lock(&mut change, room).await?;
    let gone = sqlx::query!("DELETE FROM chat_room_members WHERE room_id = $1 AND user_id = $2", room, person)
        .execute(&mut *change)
        .await?
        .rows_affected()
        > 0;
    if gone {
        sqlx::query!("UPDATE chat_rooms SET member_count = GREATEST(member_count - 1, 0) WHERE room_id = $1", room)
            .execute(&mut *change)
            .await?;
        sqlx::query!(
            "DELETE FROM chat_rooms WHERE room_id = $1
                AND NOT EXISTS (SELECT 1 FROM chat_room_members WHERE room_id = $1)",
            room
        )
        .execute(&mut *change)
        .await?;
        change.commit().await?;
        app.live.send(&[person], "room:removed", json!({ "room_id": room })).await;
        room_changed(app, room).await;
    }
    Ok(())
}

/// SQL for who may delete the group `r` and remove people: whoever has been in it the longest. That is
/// the person who started it, until they leave or delete their account.
pub(super) fn owner() -> String {
    format!(
        "(SELECT o.user_id FROM chat_room_members o WHERE o.room_id = r.room_id AND {}
        ORDER BY o.joined_at, o.user_id LIMIT 1)",
        stays("o.user_id")
    )
}

/// Refused when `me` does not run the room.
pub(super) async fn check_owner(app: &App, me: i64, room: i64) -> Result<Seat> {
    let seat = seat(app, me, room).await?;
    let sql = format!("SELECT {} AS owner FROM chat_rooms r WHERE r.room_id = $1", owner());
    let owner: Option<i64> = sqlx::query_scalar(AssertSqlSafe(sql)).bind(room).fetch_one(&app.write).await?;
    if owner != Some(me) {
        return Err(forbidden("not_owner", "forbidden"));
    }
    Ok(seat)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_group_needs_a_short_name() {
        assert_eq!(check_group(" Study ", "  ").unwrap(), ("Study", None));
        assert_eq!(check_group("a", " b ").unwrap(), ("a", Some("b")));
        assert_eq!(check_group("  ", "").unwrap_err().code, "name_required");
        assert_eq!(check_group(&"é".repeat(101), "").unwrap_err().code, "name_too_long");
        assert!(check_group(&"é".repeat(100), &"é".repeat(500)).is_ok());
        assert_eq!(check_group("a", &"b".repeat(501)).unwrap_err().code, "description_too_long");
    }
}
