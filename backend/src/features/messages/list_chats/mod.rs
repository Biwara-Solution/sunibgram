use super::{
    crypto, message,
    room::{owner, room_not_found},
    seat::blocked,
};
use crate::{
    app::App,
    features::people::{self, person::Person, privacy::stays},
    platform::{
        db::{cursor, read_cursor},
        error::Result,
        http::{Cursor, Me, Path, Query},
        text,
    },
};
use axum::{Json, extract::State};
use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;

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
pub(super) struct Room {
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
            // One room that cannot be opened, which is in the log, does not take the whole list away.
            let key = crypto::room_key(&app.config.chat_master_key, &row.encrypted_key).ok();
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
                    message: key.zip(row.last_message).and_then(|(key, sealed)| message::read_text(&key, &sealed)),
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
pub(super) async fn list(State(app): State<App>, me: Me, Query(at): Query<Cursor>) -> Result<Json<Value>> {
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

pub(super) async fn one(State(app): State<App>, me: Me, Path(room): Path<i64>) -> Result<Json<Room>> {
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
pub(super) async fn unread(State(app): State<App>, me: Me) -> Result<Json<Value>> {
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
