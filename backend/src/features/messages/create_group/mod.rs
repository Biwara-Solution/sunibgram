use super::{
    crypto,
    room::{MEMBERS_MOST, check_group, check_new_members, group_full, room_changed, without_doubles},
};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Json as Body, Me},
    },
};
use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
pub(super) struct NewGroup {
    #[serde(default)]
    name: String,
    description: Option<String>,
    #[serde(default)]
    member_ids: Vec<i64>,
}

pub(super) async fn create_group(
    State(app): State<App>,
    me: Me,
    Body(new): Body<NewGroup>,
) -> Result<(StatusCode, Json<Value>)> {
    let (name, description) = check_group(&new.name, new.description.as_deref().unwrap_or_default())?;
    let mut people = without_doubles(new.member_ids);
    people.retain(|&id| id != me.id);
    if people.len() >= MEMBERS_MOST {
        return Err(group_full());
    }
    check_new_members(&app, me.id, &people).await?;
    let key = crypto::new_key(&app.config.chat_master_key)?.1;
    people.push(me.id);
    let mut change = app.write.begin().await?;
    let room = sqlx::query_scalar!(
        "INSERT INTO chat_rooms (type, name, description, encrypted_key, member_count)
        VALUES ('group', $1, $2, $3, $4) RETURNING room_id",
        name,
        description,
        key,
        people.len() as i32
    )
    .fetch_one(&mut *change)
    .await?;
    // Whoever has been in a group the longest runs it, so the person who makes it joins first.
    sqlx::query!(
        "INSERT INTO chat_room_members (room_id, user_id, joined_at)
        SELECT $1, person, CASE WHEN person = $3 THEN now() ELSE now() + interval '1 microsecond' END
        FROM unnest($2::bigint[]) AS person",
        room,
        &people,
        me.id
    )
    .execute(&mut *change)
    .await?;
    change.commit().await?;
    room_changed(&app, room).await;
    Ok((StatusCode::CREATED, Json(json!({ "room_id": room }))))
}
