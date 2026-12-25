use super::room::{MEMBERS_MOST, check_new_members, group_full, group_seat, lock, room_changed, without_doubles};
use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::{Json as Body, Me, Path},
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashSet;

#[derive(Deserialize)]
pub(super) struct NewMembers {
    #[serde(default)]
    user_ids: Vec<i64>,
}

pub(super) async fn add_members(
    State(app): State<App>,
    me: Me,
    Path(room): Path<i64>,
    Body(new): Body<NewMembers>,
) -> Result<Json<Value>> {
    if new.user_ids.is_empty() {
        return Err(invalid("user_ids_required", "user_ids required"));
    }
    group_seat(&app, me.id, room).await?;
    if new.user_ids.len() > MEMBERS_MOST {
        return Err(group_full());
    }
    let inside: HashSet<i64> = sqlx::query_scalar!(
        "SELECT user_id FROM chat_room_members WHERE room_id = $1 AND user_id = ANY($2)",
        room,
        &new.user_ids
    )
    .fetch_all(&app.write)
    .await?
    .into_iter()
    .collect();
    let (already, people): (Vec<i64>, Vec<i64>) = new.user_ids.into_iter().partition(|id| inside.contains(id));
    let people = without_doubles(people);
    check_new_members(&app, me.id, &people).await?;

    let mut change = app.write.begin().await?;
    let count = lock(&mut change, room).await?;
    // Messages from before someone joined are not unread. Nothing is added when `me` was just removed.
    let added = sqlx::query!(
        "INSERT INTO chat_room_members (room_id, user_id, last_read_chat_id)
        SELECT $1, person, COALESCE((SELECT max(chat_id) FROM chats WHERE room_id = $1), 0)
        FROM unnest($2::bigint[]) AS person
        WHERE EXISTS (SELECT 1 FROM chat_room_members WHERE room_id = $1 AND user_id = $3)
        ON CONFLICT DO NOTHING",
        room,
        &people,
        me.id
    )
    .execute(&mut *change)
    .await?
    .rows_affected() as usize;
    if count as usize + added > MEMBERS_MOST {
        return Err(group_full());
    }
    sqlx::query!("UPDATE chat_rooms SET member_count = member_count + $2 WHERE room_id = $1", room, added as i32)
        .execute(&mut *change)
        .await?;
    change.commit().await?;
    room_changed(&app, room).await;
    Ok(Json(json!({ "message": "members added successfully", "already_members": already })))
}
