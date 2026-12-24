//! Chat rooms: opening them, the members of groups, and the list of chats.

use std::collections::{HashMap, HashSet};

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{delete, get, post},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgConnection};

use super::{Seat, blocked, crypto, done, members, not_a_member, seat, tell};
use crate::{
    app::App,
    core::{
        db::{cursor, read_cursor},
        error::{Error, Result, forbidden, invalid, not_found},
        files::Place,
        http::{Cursor, Form, Json as Body, Me, Path, Query},
        text,
    },
    people::{self, Person, stays},
};

const MEMBERS_MOST: usize = 100;
const NAME_MOST: usize = 100;
const DESCRIPTION_MOST: usize = 500;

pub fn routes() -> Router<App> {
    Router::new()
        .route("/chats/rooms/private", post(create_private))
        .route("/chats/rooms/group", post(create_group))
        .route("/chats/rooms", get(list))
        .route("/chats/unread", get(unread))
        .route("/chats/rooms/{id}", get(one).patch(update_group).delete(delete_group))
        .route("/chats/rooms/{id}/members", get(group_members).post(add_members))
        .route("/chats/rooms/{id}/members/{user_id}", delete(remove_member))
        .route("/chats/rooms/{id}/leave", delete(leave))
        .route("/chats/rooms/{id}/mute", post(mute))
}

fn room_not_found() -> Error {
    not_found("room_not_found", "chat room not found")
}

fn group_full() -> Error {
    invalid("group_full", "group is full")
}

fn target_not_found() -> Error {
    not_found("user_not_found", "target user not found")
}

async fn room_changed(app: &App, room: i64) {
    tell(app, room, "room:changed", json!({ "room_id": room })).await;
}

/// Those of `ids` whose account exists and stays.
pub async fn existing(app: &App, ids: &[i64]) -> Result<Vec<i64>> {
    Ok(sqlx::query_scalar!("SELECT user_id FROM users WHERE user_id = ANY($1) AND delete_after IS NULL", ids)
        .fetch_all(&app.read)
        .await?)
}

// Opening ---------------------------------------------------------------------------------------

/// The room of `me` and one other person.
pub struct Opened {
    pub other: i64,
    pub room: i64,
    pub key: [u8; 32],
}

/// Finds or makes the private rooms of `me` with `others`, who are all different and not `me`. The unique
/// pair key gives two people one room, also when both open it at once. The rooms stay locked.
pub async fn open_private(app: &App, change: &mut PgConnection, me: i64, others: &[i64]) -> Result<Vec<Opened>> {
    let mut pairs: Vec<(String, i64)> =
        others.iter().map(|&other| (format!("{}:{}", me.min(other), me.max(other)), other)).collect();
    // Always made in the same order, so two people who share with the same friends do not wait for each other.
    pairs.sort();
    let names: Vec<String> = pairs.iter().map(|pair| pair.0.clone()).collect();
    let there: HashSet<String> =
        sqlx::query_scalar!(r#"SELECT pair_key AS "pair!" FROM chat_rooms WHERE pair_key = ANY($1)"#, &names)
            .fetch_all(&mut *change)
            .await?
            .into_iter()
            .collect();
    let (missing, keys): (Vec<String>, Vec<String>) = names
        .iter()
        .filter(|name| !there.contains(*name))
        .map(|name| Ok((name.clone(), crypto::new_key(&app.config.chat_master_key)?.1)))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .unzip();
    if !missing.is_empty() {
        let made = sqlx::query!(
            r#"INSERT INTO chat_rooms (type, pair_key, encrypted_key, member_count)
            SELECT 'private', new.pair, new.key, 2 FROM unnest($1::text[], $2::text[]) AS new (pair, key)
            ON CONFLICT (pair_key) DO NOTHING
            RETURNING room_id, pair_key AS "pair!""#,
            &missing,
            &keys
        )
        .fetch_all(&mut *change)
        .await?;
        let other_of: HashMap<&str, i64> = pairs.iter().map(|(pair, other)| (pair.as_str(), *other)).collect();
        let (rooms, people): (Vec<i64>, Vec<i64>) =
            made.iter().flat_map(|room| [(room.room_id, me), (room.room_id, other_of[room.pair.as_str()])]).unzip();
        sqlx::query!(
            "INSERT INTO chat_room_members (room_id, user_id) SELECT * FROM unnest($1::bigint[], $2::bigint[])",
            &rooms,
            &people
        )
        .execute(&mut *change)
        .await?;
    }
    let rooms = sqlx::query!(
        r#"SELECT room_id, pair_key AS "pair!", encrypted_key FROM chat_rooms WHERE pair_key = ANY($1)
        ORDER BY room_id FOR NO KEY UPDATE"#,
        &names
    )
    .fetch_all(&mut *change)
    .await?;
    let other_of: HashMap<&str, i64> = pairs.iter().map(|(pair, other)| (pair.as_str(), *other)).collect();
    rooms
        .into_iter()
        .map(|room| {
            Ok(Opened {
                other: other_of[room.pair.as_str()],
                room: room.room_id,
                key: crypto::room_key(&app.config.chat_master_key, &room.encrypted_key)?,
            })
        })
        .collect()
}

#[derive(Deserialize)]
struct NewPrivate {
    #[serde(default)]
    target_user_id: i64,
}

async fn create_private(
    State(app): State<App>,
    me: Me,
    Body(new): Body<NewPrivate>,
) -> Result<(StatusCode, Json<Value>)> {
    let other = new.target_user_id;
    if other == me.id {
        return Err(invalid("chat_self", "cannot create private room with yourself"));
    }
    let tie = people::tie(&app, me.id, other)
        .await
        .map_err(|error| if error.is("user_not_found") { target_not_found() } else { error })?;
    if tie.blocked {
        return Err(people::is_blocked());
    }
    let mut change = app.write.begin().await?;
    let room = open_private(&app, &mut change, me.id, &[other]).await?.first().ok_or_else(room_not_found)?.room;
    change.commit().await?;
    Ok((StatusCode::CREATED, Json(json!({ "room_id": room }))))
}

// Groups ----------------------------------------------------------------------------------------

/// The name and description of a group, without the spaces around them.
fn check_group<'a>(name: &'a str, description: &'a str) -> Result<(&'a str, Option<&'a str>)> {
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
fn without_doubles(mut ids: Vec<i64>) -> Vec<i64> {
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// Refuses accounts that are gone, and anyone in a block with the person who adds them.
async fn check_new_members(app: &App, me: i64, people: &[i64]) -> Result<()> {
    if existing(app, people).await?.len() != people.len() {
        return Err(target_not_found());
    }
    if !people::blocked_among(app, me, people).await?.is_empty() {
        return Err(people::is_blocked());
    }
    Ok(())
}

#[derive(Deserialize)]
struct NewGroup {
    #[serde(default)]
    name: String,
    description: Option<String>,
    #[serde(default)]
    member_ids: Vec<i64>,
}

async fn create_group(State(app): State<App>, me: Me, Body(new): Body<NewGroup>) -> Result<(StatusCode, Json<Value>)> {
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

/// Locks a group before its members change. Rooms are locked before their members everywhere.
async fn lock(change: &mut PgConnection, room: i64) -> Result<i32> {
    sqlx::query_scalar!("SELECT member_count FROM chat_rooms WHERE room_id = $1 FOR NO KEY UPDATE", room)
        .fetch_optional(change)
        .await?
        .ok_or_else(room_not_found)
}

async fn group_seat(app: &App, me: i64, room: i64) -> Result<Seat> {
    let seat = seat(app, me, room).await?;
    seat.a_group()?;
    Ok(seat)
}

#[derive(Deserialize)]
struct NewMembers {
    #[serde(default)]
    user_ids: Vec<i64>,
}

async fn add_members(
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

/// Takes someone out of a group, and the group goes too when nobody is left.
async fn take_out(app: &App, room: i64, person: i64) -> Result<()> {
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

async fn leave(State(app): State<App>, me: Me, Path(room): Path<i64>) -> Result<Json<Value>> {
    group_seat(&app, me.id, room).await?;
    take_out(&app, room, me.id).await?;
    done("left group successfully")
}

/// SQL for who may delete the group `r` and remove people: whoever has been in it the longest. That is
/// the person who started it, until they leave or delete their account.
fn owner() -> String {
    format!(
        "(SELECT o.user_id FROM chat_room_members o WHERE o.room_id = r.room_id AND {}
        ORDER BY o.joined_at, o.user_id LIMIT 1)",
        stays("o.user_id")
    )
}

/// Refused when `me` does not run the room.
async fn check_owner(app: &App, me: i64, room: i64) -> Result<Seat> {
    let seat = seat(app, me, room).await?;
    let sql = format!("SELECT {} AS owner FROM chat_rooms r WHERE r.room_id = $1", owner());
    let owner: Option<i64> = sqlx::query_scalar(AssertSqlSafe(sql)).bind(room).fetch_one(&app.write).await?;
    if owner != Some(me) {
        return Err(forbidden("not_owner", "forbidden"));
    }
    Ok(seat)
}

async fn remove_member(State(app): State<App>, me: Me, Path((room, person)): Path<(i64, i64)>) -> Result<Json<Value>> {
    let seat = check_owner(&app, me.id, room).await?;
    if !seat.group || person == me.id {
        return Err(forbidden("not_owner", "forbidden"));
    }
    take_out(&app, room, person).await?;
    done("member removed successfully")
}

async fn delete_group(State(app): State<App>, me: Me, Path(room): Path<i64>) -> Result<Json<Value>> {
    check_owner(&app, me.id, room).await?.a_group()?;
    let people = members(&app, room).await?;
    // The database removes the messages, files and members of the room with it.
    sqlx::query!("DELETE FROM chat_rooms WHERE room_id = $1 AND type = 'group'", room).execute(&app.write).await?;
    app.live.send(&people, "room:removed", json!({ "room_id": room })).await;
    done("group deleted successfully")
}

/// A form, so a photo can come with the name and description.
async fn update_group(State(app): State<App>, me: Me, Path(room): Path<i64>, form: Form) -> Result<Json<Value>> {
    group_seat(&app, me.id, room).await?;
    let (name, description) = check_group(form.text("name"), form.text("description"))?;
    let avatar = match form.file("avatar") {
        Some(file) => Some(app.files.store_image(Place::GroupAvatar, file).await?),
        None => None,
    };
    let saved = sqlx::query!(
        "UPDATE chat_rooms SET name = $2, description = $3,
            avatar_object_name = COALESCE($4, avatar_object_name), updated_at = now()
        WHERE room_id = $1",
        room,
        name,
        description,
        avatar
    )
    .execute(&app.write)
    .await;
    if !saved.as_ref().is_ok_and(|saved| saved.rows_affected() > 0) {
        app.files.drop(avatar.as_slice()).await;
        saved?;
        return Err(room_not_found());
    }
    room_changed(&app, room).await;
    done("group updated successfully")
}

#[derive(Serialize)]
struct Member {
    user_id: i64,
    username: String,
    name: String,
    faculty_name: String,
    avatar_url: String,
}

async fn group_members(State(app): State<App>, me: Me, Path(room): Path<i64>) -> Result<Json<Value>> {
    group_seat(&app, me.id, room).await?;
    let sql = format!(
        "SELECT m.user_id FROM chat_room_members m
        WHERE m.room_id = $2 AND {} AND NOT {} ORDER BY m.joined_at, m.user_id",
        stays("m.user_id"),
        blocked("m.user_id")
    );
    let ids: Vec<i64> = sqlx::query_scalar(AssertSqlSafe(sql)).bind(me.id).bind(room).fetch_all(&app.read).await?;
    let data: Vec<Member> = people::views(&app, &ids)
        .await?
        .into_iter()
        .map(|person| Member {
            user_id: person.user_id,
            username: person.username,
            name: person.name,
            faculty_name: person.faculty_name,
            avatar_url: person.avatar_url,
        })
        .collect();
    Ok(Json(json!({ "data": data })))
}

async fn mute(State(app): State<App>, me: Me, Path(room): Path<i64>) -> Result<Json<Value>> {
    let muted = sqlx::query_scalar!(
        "UPDATE chat_room_members SET is_muted = NOT is_muted WHERE room_id = $1 AND user_id = $2 RETURNING is_muted",
        room,
        me.id
    )
    .fetch_optional(&app.write)
    .await?
    .ok_or_else(not_a_member)?;
    Ok(Json(json!({ "is_muted": muted })))
}

// The list of chats -----------------------------------------------------------------------------

#[derive(sqlx::FromRow)]
struct RoomRow {
    room_id: i64,
    kind: String,
    name: Option<String>,
    description: Option<String>,
    avatar: String,
    member_count: i32,
    encrypted_key: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    is_muted: bool,
    other_id: Option<i64>,
    is_owner: bool,
    blocked_by: String,
    last_id: Option<i64>,
    last_sender: Option<i64>,
    last_message: Option<String>,
    last_gif: Option<String>,
    last_at: Option<DateTime<Utc>>,
    last_media: Option<String>,
    last_shared: Option<bool>,
    unread: i64,
}

/// Chooses the rooms first, then looks up the rest for those only. `$1` is the viewer and `$2` the limit.
/// A private room whose other person deleted their account stays, without a name.
fn rooms_sql(which: &str) -> String {
    let stays_other = stays("other.user_id");
    let owner = owner();
    format!(
        "WITH page AS (
            SELECT r.room_id, r.type AS kind, r.name, r.description, r.avatar_object_name AS avatar, r.member_count,
                r.encrypted_key, r.created_at, r.updated_at, m.is_muted, m.last_read_chat_id,
                other.user_id AS other_id,
                COALESCE(r.type = 'group' AND m.user_id = {owner}, false) AS is_owner,
                CASE WHEN r.type = 'group' THEN ''
                    WHEN other.user_id IS NULL OR NOT {stays_other} THEN 'them'
                    WHEN EXISTS (SELECT 1 FROM user_blocks WHERE blocker_id = $1 AND blocked_id = other.user_id)
                        THEN 'you'
                    WHEN EXISTS (SELECT 1 FROM user_blocks WHERE blocker_id = other.user_id AND blocked_id = $1)
                        THEN 'them'
                    ELSE '' END AS blocked_by
            FROM chat_room_members m
            JOIN chat_rooms r ON r.room_id = m.room_id
            LEFT JOIN LATERAL (
                SELECT o.user_id FROM chat_room_members o
                WHERE r.type = 'private' AND o.room_id = r.room_id AND o.user_id <> $1 LIMIT 1
            ) other ON true
            WHERE m.user_id = $1 AND {which}
            ORDER BY r.updated_at DESC, r.room_id DESC LIMIT $2
        )
        SELECT page.*, last.chat_id AS last_id, last.sender_id AS last_sender, last.message AS last_message,
            last.gif_url AS last_gif, last.created_at AS last_at, last.media_type AS last_media,
            last.shared AS last_shared, unread.total AS unread
        FROM page
        LEFT JOIN LATERAL (
            SELECT c.chat_id, c.sender_id, c.message, c.gif_url, c.created_at,
                c.shared_thread_id IS NOT NULL AS shared,
                (SELECT media_type FROM chat_media cm WHERE cm.chat_id = c.chat_id ORDER BY cm.media_id LIMIT 1)
                    AS media_type
            FROM chats c WHERE c.room_id = page.room_id AND c.deleted_at IS NULL
            ORDER BY c.chat_id DESC LIMIT 1
        ) last ON true
        CROSS JOIN LATERAL (
            SELECT count(*) AS total FROM (
                SELECT 1 FROM chats c
                WHERE c.room_id = page.room_id AND c.deleted_at IS NULL
                    AND c.chat_id > page.last_read_chat_id AND c.sender_id <> $1
                LIMIT 100
            ) newer
        ) unread
        ORDER BY page.updated_at DESC, page.room_id DESC"
    )
}

#[derive(Serialize)]
struct Room {
    room_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    avatar_url: String,
    #[serde(rename = "type")]
    kind: String,
    member_count: i32,
    is_muted: bool,
    unread_count: i64,
    /// May delete the group and remove people.
    is_owner: bool,
    /// "you" or "them".
    #[serde(skip_serializing_if = "String::is_empty")]
    blocked_by: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    other_user: Option<Other>,
    #[serde(skip_serializing_if = "Option::is_none")]
    last_message: Option<Last>,
    created_at: String,
    updated_at: String,
}

#[derive(Serialize)]
struct Other {
    user_id: i64,
    username: String,
    name: String,
    faculty_name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    avatar_url: String,
}

#[derive(Serialize)]
struct Last {
    chat_id: i64,
    sender_id: i64,
    sender_username: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    gif_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    media_type: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    shared_post: bool,
    created_at: String,
}

async fn answers(app: &App, rows: Vec<RoomRow>) -> Result<Vec<Room>> {
    let ids: Vec<i64> = rows.iter().flat_map(|row| [row.other_id, row.last_sender]).flatten().collect();
    let people = people::load(app, &ids).await?;
    rows.into_iter()
        .map(|row| {
            let key = crypto::room_key(&app.config.chat_master_key, &row.encrypted_key)?;
            // Someone who is leaving has no name, and is then not shown.
            let other = row.other_id.and_then(|id| people.get(&id)).filter(|person| !person.username.is_empty());
            let other_user = other.map(|person: &Person| Other {
                user_id: person.id,
                username: person.username.clone(),
                name: person.name.clone(),
                faculty_name: person.faculty_name.clone().unwrap_or_default(),
                avatar_url: app.files.url(&person.avatar),
            });
            let last_message = match (row.last_id, row.last_sender, row.last_at) {
                (Some(chat_id), Some(sender_id), Some(at)) => Some(Last {
                    chat_id,
                    sender_id,
                    sender_username: people.get(&sender_id).map(|p| p.username.clone()).unwrap_or_default(),
                    message: row.last_message.and_then(|sealed| super::chats::read_text(&key, &sealed)),
                    gif_url: row.last_gif,
                    media_type: row.last_media,
                    shared_post: row.last_shared.unwrap_or_default(),
                    created_at: text::time(at),
                }),
                _ => None,
            };
            Ok(Room {
                room_id: row.room_id,
                name: row.name,
                description: row.description,
                avatar_url: app.files.url(&row.avatar),
                kind: row.kind,
                member_count: row.member_count,
                is_muted: row.is_muted,
                unread_count: row.unread,
                is_owner: row.is_owner,
                blocked_by: row.blocked_by,
                other_user,
                last_message,
                created_at: text::time(row.created_at),
                updated_at: text::time(row.updated_at),
            })
        })
        .collect()
}

/// A room with someone in a block is not in the list.
async fn list(State(app): State<App>, me: Me, Query(at): Query<Cursor>) -> Result<Json<Value>> {
    let after = if at.is_first() { None } else { Some(read_cursor(at.at())?) };
    let sql = rooms_sql(&format!(
        "($3::timestamptz IS NULL OR (r.updated_at, r.room_id) < ($3, $4)) AND NOT {}",
        blocked("other.user_id")
    ));
    let mut rows: Vec<RoomRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(me.id)
        .bind(at.limit() as i64 + 1)
        .bind(after.map(|(time, _)| time))
        .bind(after.map_or(0, |(_, room)| room))
        .fetch_all(&app.read)
        .await?;
    let more = rows.len() > at.limit();
    rows.truncate(at.limit());
    let next = rows.last().filter(|_| more).map(|last| cursor(last.updated_at, last.room_id));
    let meta = next.map_or_else(|| json!({}), |next| json!({ "next_cursor": next }));
    Ok(Json(json!({ "data": answers(&app, rows).await?, "meta": meta })))
}

async fn one(State(app): State<App>, me: Me, Path(room): Path<i64>) -> Result<Json<Room>> {
    let rows: Vec<RoomRow> = sqlx::query_as(AssertSqlSafe(rooms_sql("r.room_id = $3")))
        .bind(me.id)
        .bind(1_i64)
        .bind(room)
        .fetch_all(&app.read)
        .await?;
    answers(&app, rows).await?.pop().map(Json).ok_or_else(room_not_found)
}

/// What the Messages badge needs. A muted room does not count for it, so the app gets both lists. A chat
/// that is closed by a block or by someone who left cannot be marked read, so it is never unread.
async fn unread(State(app): State<App>, me: Me) -> Result<Json<Value>> {
    let rooms = sqlx::query!(
        r#"SELECT room_id AS "room_id!", is_muted AS "is_muted!", unread AS "unread!" FROM (
            SELECT m.room_id, m.is_muted, EXISTS (
                SELECT 1 FROM chats c WHERE c.room_id = m.room_id AND c.chat_id > m.last_read_chat_id
                    AND c.deleted_at IS NULL AND c.sender_id <> $1
            ) AND EXISTS (
                SELECT 1 FROM chat_rooms r WHERE r.room_id = m.room_id AND (r.type = 'group' OR EXISTS (
                    SELECT 1 FROM chat_room_members o JOIN users u ON u.user_id = o.user_id
                    WHERE o.room_id = r.room_id AND o.user_id <> $1 AND u.delete_after IS NULL AND NOT EXISTS (
                        SELECT 1 FROM user_blocks b
                        WHERE (b.blocker_id, b.blocked_id) IN (($1, o.user_id), (o.user_id, $1))
                    )
                ))
            ) AS unread
            FROM chat_room_members m WHERE m.user_id = $1
        ) rooms WHERE unread OR is_muted"#,
        me.id
    )
    .fetch_all(&app.read)
    .await?;
    let unread: Vec<i64> = rooms.iter().filter(|room| room.unread).map(|room| room.room_id).collect();
    let muted: Vec<i64> = rooms.iter().filter(|room| room.is_muted).map(|room| room.room_id).collect();
    Ok(Json(json!({ "unread": unread, "muted": muted })))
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
