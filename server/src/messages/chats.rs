//! Messages: sending, reading, editing, taking back and reacting.

use std::collections::HashMap;

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    middleware::from_fn_with_state,
    routing::{delete, get, patch, post},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgConnection, PgPool};

use super::{check_text, crypto, done, seat, tell};
use crate::{
    app::App,
    core::{
        db::invalid_cursor,
        error::{Error, Result, forbidden, invalid, not_found},
        files::{Place, check_size},
        http::{Cursor, Form, Json as Body, Me, Path, Query, Upload, once},
        photos, text,
    },
    people::{self, stays},
    posts::{self, visible},
};

const FILES_MOST: usize = 4;
const FILE_MB: usize = 20;
const GIF_MOST: usize = 2000;
const EMOJI_MOST: usize = 32;
/// How much of a shared post a message shows.
const SHARED_MOST: usize = 280;

pub fn routes(app: &App) -> Router<App> {
    Router::new()
        .route("/chats/rooms/{id}/messages", get(page).merge(post(send).layer(from_fn_with_state(app.clone(), once))))
        .route("/chats/messages/{id}", patch(edit).delete(unsend))
        .route("/chats/messages/read", post(mark_read))
        .route("/chats/messages/{id}/reactions", post(react))
        .route("/chats/messages/{id}/reactions/{emoji}", delete(unreact))
}

fn message_not_found() -> Error {
    not_found("message_not_found", "chat not found")
}

fn not_yours() -> Error {
    forbidden("not_sender", "forbidden")
}

/// The words of a stored message. None when they cannot be read, which is in the log.
pub fn read_text(key: &[u8; 32], sealed: &str) -> Option<String> {
    crypto::open(key, sealed).ok().and_then(|plain| String::from_utf8(plain).ok())
}

// Checks ----------------------------------------------------------------------------------------

/// Only GIFs from Klipy. Every reader's app loads this address, so nothing that a browser could read as
/// another server gets through.
fn check_gif(url: &str) -> Result<()> {
    let wrong = |message: &str| invalid("bad_gif", message);
    if text::length(url) > GIF_MOST {
        return Err(wrong("gifURL must be 2000 characters or less"));
    }
    let rest = url.strip_prefix("https://").filter(|_| !url.contains(|c: char| c.is_whitespace() || c.is_control()));
    let host = rest.and_then(|rest| rest.split(['/', '?', '#']).next()).filter(|host| {
        !host.is_empty() && host.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':'))
    });
    let Some(host) = host else { return Err(wrong("gif_url must be a valid HTTPS URL")) };
    let host = host.split(':').next().unwrap_or_default().to_ascii_lowercase();
    if host == "klipy.com" || host.ends_with(".klipy.com") {
        return Ok(());
    }
    Err(wrong("gif_url must be from Klipy"))
}

/// The type of a file, by its first bytes. A voice note starts like a video, so its name, and for WebM
/// the codecs inside, tell which of the two it is.
fn media_type(file: &Upload) -> Result<String> {
    let extension = file.extension();
    let known = [
        ".jpg", ".jpeg", ".png", ".gif", ".webp", ".mp4", ".mov", ".avi", ".mkv", ".webm", ".ogg", ".mp3", ".m4a",
        ".wav",
    ];
    if !known.contains(&extension.as_str()) {
        return Err(invalid("file_type", "only image, video, and audio files are allowed"));
    }
    check_size(file, FILE_MB)?;
    let kind = photos::kind(&file.data)?;
    let sound = match extension.as_str() {
        ".ogg" | ".mp3" | ".m4a" | ".wav" => true,
        ".webm" => {
            let head = &file.data[..file.data.len().min(4096)];
            ![&b"V_VP"[..], b"V_AV1", b"V_MPEG"].iter().any(|codec| head.windows(codec.len()).any(|at| at == *codec))
        }
        _ => false,
    };
    match kind.split_once('/') {
        Some(("video", rest)) if sound => Ok(format!("audio/{rest}")),
        Some(("image" | "video" | "audio", _)) => Ok(kind.to_owned()),
        _ => Err(invalid("file_type", format!("media content type {kind} is not allowed"))),
    }
}

// What the app gets ------------------------------------------------------------------------------

#[derive(Serialize)]
struct Message {
    chat_id: i64,
    room_id: i64,
    sender: Sender,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_to: Option<Quoted>,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    gif_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    shared_thread: Option<SharedPost>,
    media: Vec<MediaView>,
    reactions: Vec<Reactions>,
    is_edited: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    edited_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    deleted_at: Option<String>,
    created_at: String,
}

#[derive(Clone, Serialize)]
struct Sender {
    id: i64,
    username: String,
}

#[derive(Serialize)]
struct Quoted {
    chat_id: i64,
    sender: Sender,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    gif_url: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    deleted: bool,
}

#[derive(Serialize)]
struct SharedPost {
    thread_id: i64,
    content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    author: Option<Author>,
    #[serde(skip_serializing_if = "Option::is_none")]
    community_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    created_at: Option<String>,
    deleted: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    is_day_post: bool,
}

#[derive(Serialize)]
struct Author {
    user_id: i64,
    username: String,
    name: String,
}

#[derive(Serialize)]
struct MediaView {
    media_id: i64,
    url: String,
    small_url: String,
    media_type: String,
    file_size: i64,
}

#[derive(Debug, PartialEq, Serialize)]
struct Reactions {
    emoji: String,
    count: usize,
    user_ids: Vec<i64>,
}

/// In the order the emoji came, so the line under a message does not change on its own.
fn group_reactions(reactions: impl IntoIterator<Item = (String, i64)>) -> Vec<Reactions> {
    let mut groups: Vec<Reactions> = Vec::new();
    for (emoji, user) in reactions {
        match groups.iter_mut().find(|group| group.emoji == emoji) {
            Some(group) => {
                group.count += 1;
                group.user_ids.push(user);
            }
            None => groups.push(Reactions { emoji, count: 1, user_ids: vec![user] }),
        }
    }
    groups
}

fn shortened(content: &str) -> String {
    match content.char_indices().nth(SHARED_MOST) {
        Some((end, _)) => format!("{}…", &content[..end]),
        None => content.to_owned(),
    }
}

struct Stored {
    chat_id: i64,
    room_id: i64,
    sender_id: i64,
    message: Option<String>,
    gif_url: Option<String>,
    shared_thread_id: Option<i64>,
    edited_at: Option<DateTime<Utc>>,
    deleted_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    quoted_id: Option<i64>,
    quoted_sender: Option<i64>,
    quoted_message: Option<String>,
    quoted_gif: Option<String>,
    quoted_deleted: Option<DateTime<Utc>>,
}

/// The messages of a room below `before`, newest first. Unsent ones are there too, so a conversation
/// still makes sense.
async fn stored(pool: &PgPool, room: i64, before: i64, limit: i64) -> Result<Vec<Stored>> {
    Ok(sqlx::query_as!(
        Stored,
        r#"SELECT c.chat_id, c.room_id, c.sender_id, c.message, c.gif_url, c.shared_thread_id, c.edited_at,
            c.deleted_at, c.created_at, q.chat_id AS "quoted_id?", q.sender_id AS "quoted_sender?",
            q.message AS "quoted_message?", q.gif_url AS "quoted_gif?", q.deleted_at AS "quoted_deleted?"
        FROM chats c LEFT JOIN chats q ON q.chat_id = c.reply_to_id AND c.deleted_at IS NULL
        WHERE c.room_id = $1 AND c.chat_id < $2
        ORDER BY c.chat_id DESC LIMIT $3"#,
        room,
        before,
        limit
    )
    .fetch_all(pool)
    .await?)
}

async fn answers(app: &App, viewer: i64, key: &[u8; 32], rows: Vec<Stored>) -> Result<Vec<Message>> {
    let ids: Vec<i64> = rows.iter().filter(|row| row.deleted_at.is_none()).map(|row| row.chat_id).collect();
    let files = sqlx::query!(
        "SELECT chat_id, media_id, object_name, media_type, file_size FROM chat_media
        WHERE chat_id = ANY($1) ORDER BY media_id",
        &ids
    )
    .fetch_all(&app.read)
    .await?;
    let reactions = sqlx::query!(
        "SELECT chat_id, emoji, user_id FROM chat_reactions WHERE chat_id = ANY($1)
        ORDER BY created_at, user_id, emoji",
        &ids
    )
    .fetch_all(&app.read)
    .await?;
    let public = format!("{}/", app.config.storage.public_url);
    let mut media: HashMap<i64, Vec<MediaView>> = HashMap::new();
    for file in files {
        // The name of the small copy, for a private link to it.
        let small = app.files.small_url(&file.object_name);
        let small = small.strip_prefix(&public).unwrap_or(&file.object_name);
        media.entry(file.chat_id).or_default().push(MediaView {
            media_id: file.media_id,
            url: app.files.link(&file.object_name).await?,
            small_url: app.files.link(small).await?,
            media_type: file.media_type,
            file_size: file.file_size,
        });
    }

    let shared: Vec<i64> = rows.iter().filter_map(|row| row.shared_thread_id).collect();
    let posts = posts::load(app, &shared).await?;
    let seen = visible::among(app, viewer, &shared).await?;
    let ids: Vec<i64> = rows
        .iter()
        .flat_map(|row| [Some(row.sender_id), row.quoted_sender])
        .flatten()
        .chain(posts.values().map(|post| post.user_id))
        .collect();
    let people = people::load(app, &ids).await?;
    let sender = |id: i64| Sender { id, username: people.get(&id).map(|p| p.username.clone()).unwrap_or_default() };

    Ok(rows
        .into_iter()
        .map(|row| {
            let reply_to = row.quoted_id.zip(row.quoted_sender).map(|(chat_id, by)| {
                let deleted = row.quoted_deleted.is_some();
                Quoted {
                    chat_id,
                    sender: sender(by),
                    message: row.quoted_message.as_deref().and_then(|sealed| read_text(key, sealed)),
                    gif_url: row.quoted_gif.clone(),
                    deleted,
                }
            });
            let shared_thread = row.shared_thread_id.map(|id| {
                // The reader's own post always shows, so an answer to a 24-hour post makes sense after it
                // ended.
                let post = posts.get(&id).filter(|post| post.user_id == viewer || seen.contains(&id));
                let author = post.and_then(|post| people.get(&post.user_id));
                match post.zip(author.filter(|person| !person.username.is_empty())) {
                    Some((post, person)) => SharedPost {
                        thread_id: id,
                        content: shortened(&post.content),
                        author: Some(Author {
                            user_id: person.id,
                            username: person.username.clone(),
                            name: person.name.clone(),
                        }),
                        community_name: post.community_name.clone(),
                        created_at: Some(text::time(post.created_at)),
                        deleted: false,
                        is_day_post: post.is_day_post(),
                    },
                    None => SharedPost {
                        thread_id: id,
                        content: String::new(),
                        author: None,
                        community_name: None,
                        created_at: None,
                        deleted: true,
                        is_day_post: false,
                    },
                }
            });
            let reactions = reactions.iter().filter(|reaction| reaction.chat_id == row.chat_id);
            Message {
                chat_id: row.chat_id,
                room_id: row.room_id,
                sender: sender(row.sender_id),
                reply_to,
                message: row.message.as_deref().and_then(|sealed| read_text(key, sealed)),
                gif_url: row.gif_url,
                shared_thread,
                media: media.remove(&row.chat_id).unwrap_or_default(),
                reactions: group_reactions(reactions.map(|r| (r.emoji.clone(), r.user_id))),
                is_edited: row.edited_at.is_some(),
                edited_at: row.edited_at.map(text::time),
                deleted_at: row.deleted_at.map(text::time),
                created_at: text::time(row.created_at),
            }
        })
        .collect())
}

/// The newest message that every member has read, and when someone else last read.
async fn read_up_to(app: &App, viewer: i64, room: i64) -> Result<(i64, Option<DateTime<Utc>>)> {
    let sql = format!(
        "SELECT COALESCE(min(m.last_read_chat_id), 0) AS up_to, max(m.last_read_at) FILTER (WHERE m.user_id <> $2) AS at
        FROM chat_room_members m WHERE m.room_id = $1 AND {}",
        stays("m.user_id")
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql)).bind(room).bind(viewer).fetch_one(&app.write).await?)
}

// Routes ----------------------------------------------------------------------------------------

async fn page(State(app): State<App>, me: Me, Path(room): Path<i64>, Query(at): Query<Cursor>) -> Result<Json<Value>> {
    let seat = seat(&app, me.id, room).await?;
    let before = if at.is_first() {
        i64::MAX
    } else {
        at.at().parse::<i64>().ok().filter(|before| *before >= 0).ok_or_else(invalid_cursor)?
    };
    let mut rows = stored(&app.read, room, before, at.limit() as i64 + 1).await?;
    let more = rows.len() > at.limit();
    rows.truncate(at.limit());
    let mut meta = json!({});
    if let Some(last) = rows.last().filter(|_| more) {
        meta["next_cursor"] = last.chat_id.to_string().into();
    }
    let (up_to, read_at) = read_up_to(&app, me.id, room).await?;
    meta["read_up_to"] = up_to.into();
    if let Some(read_at) = read_at {
        meta["read_at"] = text::time(read_at).into();
    }
    Ok(Json(json!({ "data": answers(&app, me.id, &seat.key, rows).await?, "meta": meta })))
}

/// After new messages: their rooms move to the top of the list, and the sender has read them.
pub async fn sent(change: &mut PgConnection, sender: i64, rooms: &[i64], chats: &[i64]) -> Result<()> {
    sqlx::query!("UPDATE chat_rooms SET updated_at = now() WHERE room_id = ANY($1)", rooms)
        .execute(&mut *change)
        .await?;
    sqlx::query!(
        "UPDATE chat_room_members m SET last_read_chat_id = GREATEST(m.last_read_chat_id, sent.chat)
        FROM unnest($1::bigint[], $2::bigint[]) AS sent (room, chat)
        WHERE m.room_id = sent.room AND m.user_id = $3",
        rooms,
        chats,
        sender
    )
    .execute(&mut *change)
    .await?;
    Ok(())
}

async fn send(State(app): State<App>, me: Me, Path(room): Path<i64>, form: Form) -> Result<(StatusCode, Json<Value>)> {
    let message = check_text(form.text("message"))?;
    let gif = Some(form.text("gif_url").trim()).filter(|gif| !gif.is_empty());
    gif.map(check_gif).transpose()?;
    let reply_to = form.text("reply_to_id").trim().parse::<i64>().ok().filter(|id| *id > 0);
    let files = form.files("files");
    if message.is_empty() && gif.is_none() && files.is_empty() {
        return Err(invalid("message_empty", "message or media is required"));
    }
    if files.len() > FILES_MOST {
        return Err(invalid("too_many_files", format!("maximum {FILES_MOST} media files allowed per message")));
    }
    let types = files.iter().map(media_type).collect::<Result<Vec<_>>>()?;
    let seat = seat(&app, me.id, room).await?;
    seat.may_write()?;
    if let Some(reply_to) = reply_to {
        // A message of another room would hand its words to people who are not in it.
        sqlx::query_scalar!(
            "SELECT chat_id FROM chats WHERE chat_id = $1 AND room_id = $2 AND deleted_at IS NULL",
            reply_to,
            room
        )
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(message_not_found)?;
    }
    let sealed = if message.is_empty() { None } else { Some(crypto::seal(&seat.key, message.as_bytes())?) };

    let names = app.files.store_all(Place::Chat, &files).await?;
    let sizes: Vec<i64> = files.iter().map(|file| file.data.len() as i64).collect();
    let saving = async {
        let mut change = app.write.begin().await?;
        let chat = sqlx::query_scalar!(
            "INSERT INTO chats (room_id, sender_id, reply_to_id, message, gif_url) VALUES ($1, $2, $3, $4, $5)
            RETURNING chat_id",
            room,
            me.id,
            reply_to,
            sealed,
            gif
        )
        .fetch_one(&mut *change)
        .await?;
        sqlx::query!(
            "INSERT INTO chat_media (chat_id, object_name, media_type, file_size)
            SELECT $1, file.name, file.kind, file.size
            FROM unnest($2::text[], $3::text[], $4::bigint[]) WITH ORDINALITY AS file (name, kind, size, place)
            ORDER BY place",
            chat,
            &names,
            &types,
            &sizes
        )
        .execute(&mut *change)
        .await?;
        sent(&mut change, me.id, &[room], &[chat]).await?;
        change.commit().await?;
        Ok::<i64, Error>(chat)
    };
    let chat = match saving.await {
        Ok(chat) => chat,
        Err(error) => {
            app.files.drop(&names).await;
            return Err(error);
        }
    };
    let rows = stored(&app.write, room, chat + 1, 1).await?;
    let message = answers(&app, me.id, &seat.key, rows).await?.pop().ok_or_else(message_not_found)?;
    let message = serde_json::to_value(message)?;
    tell(&app, room, "message:new", message.clone()).await;
    Ok((StatusCode::CREATED, Json(json!({ "data": message }))))
}

/// The room and sender of a message that was not taken back.
async fn find(app: &App, chat: i64) -> Result<(i64, i64)> {
    let found = sqlx::query!("SELECT room_id, sender_id FROM chats WHERE chat_id = $1 AND deleted_at IS NULL", chat)
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(message_not_found)?;
    Ok((found.room_id, found.sender_id))
}

#[derive(Deserialize)]
struct Edited {
    #[serde(default)]
    message: String,
}

async fn edit(State(app): State<App>, me: Me, Path(chat): Path<i64>, Body(new): Body<Edited>) -> Result<Json<Value>> {
    let message = check_text(&new.message)?;
    if message.is_empty() {
        return Err(invalid("message_empty", "message must not be empty"));
    }
    let (room, sender) = find(&app, chat).await?;
    if sender != me.id {
        return Err(not_yours());
    }
    // Someone who left, was removed or is blocked must not reach the others through an old message.
    let seat = seat(&app, me.id, room).await?;
    seat.may_write()?;
    let changed = sqlx::query!(
        "UPDATE chats SET message = $2, edited_at = now() WHERE chat_id = $1 AND deleted_at IS NULL",
        chat,
        crypto::seal(&seat.key, message.as_bytes())?
    )
    .execute(&app.write)
    .await?;
    if changed.rows_affected() == 0 {
        return Err(message_not_found());
    }
    let news = json!({ "chat_id": chat, "room_id": room, "sender_id": sender, "message": message, "is_edited": true });
    tell(&app, room, "message:edited", news).await;
    done("chat updated successfully")
}

/// The row stays, so a conversation still makes sense, and nothing of what was in it. Also someone who is
/// no longer in the room can take their words back.
async fn unsend(State(app): State<App>, me: Me, Path(chat): Path<i64>) -> Result<Json<Value>> {
    let (room, sender) = find(&app, chat).await?;
    if sender != me.id {
        return Err(not_yours());
    }
    let mut change = app.write.begin().await?;
    let gone = sqlx::query!(
        "UPDATE chats SET deleted_at = now(), message = NULL, gif_url = NULL, shared_thread_id = NULL
        WHERE chat_id = $1 AND deleted_at IS NULL",
        chat
    )
    .execute(&mut *change)
    .await?;
    if gone.rows_affected() == 0 {
        return Err(message_not_found());
    }
    sqlx::query!("DELETE FROM chat_media WHERE chat_id = $1", chat).execute(&mut *change).await?;
    sqlx::query!("DELETE FROM chat_reactions WHERE chat_id = $1", chat).execute(&mut *change).await?;
    change.commit().await?;
    let news = json!({ "chat_id": chat, "room_id": room, "sender_id": sender, "deleted_by": me.id });
    tell(&app, room, "message:deleted", news).await;
    done("chat unsent successfully")
}

#[derive(Deserialize)]
struct Read {
    #[serde(default)]
    room_id: i64,
    #[serde(default)]
    chat_id: i64,
}

async fn mark_read(State(app): State<App>, me: Me, Body(read): Body<Read>) -> Result<StatusCode> {
    let Read { room_id: room, chat_id: chat } = read;
    if room <= 0 || chat <= 0 {
        return Err(invalid("bad_request", "invalid request body"));
    }
    // No read receipts to someone in a block.
    seat(&app, me.id, room).await?.may_write()?;
    let (before, _) = read_up_to(&app, me.id, room).await?;
    let moved = sqlx::query!(
        "UPDATE chat_room_members SET last_read_chat_id = $3, last_read_at = now()
        WHERE room_id = $1 AND user_id = $2 AND last_read_chat_id < $3
            AND EXISTS (SELECT 1 FROM chats WHERE chat_id = $3 AND room_id = $1)",
        room,
        me.id,
        chat
    )
    .execute(&app.write)
    .await?;
    if moved.rows_affected() > 0 {
        let (up_to, _) = read_up_to(&app, me.id, room).await?;
        let news = json!({ "room_id": room, "read_by": me.id, "read_up_to": up_to, "read_at": text::time(Utc::now()) });
        if up_to != before {
            tell(&app, room, "message:read", news).await;
        } else {
            // Only for the other devices of the reader. In a group it is no news for the rest.
            app.live.send(&[me.id], "message:read", news).await;
        }
    }
    Ok(StatusCode::NO_CONTENT)
}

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
struct Emoji {
    #[serde(default)]
    emoji: String,
}

async fn react(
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

async fn unreact(State(app): State<App>, me: Me, Path((chat, emoji)): Path<(i64, String)>) -> Result<Json<Value>> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gif_comes_from_klipy_only() {
        for url in ["https://klipy.com/a.gif", "https://Static.KLIPY.com:443/a.gif?x=1"] {
            assert!(check_gif(url).is_ok(), "{url}");
        }
        for url in [
            "http://klipy.com/a.gif",
            "https://evil.com/klipy.com",
            "https://evilklipy.com/a.gif",
            "https://klipy.com.evil.com/a.gif",
            "https://evil.com\\.klipy.com/a.gif",
            "https://evil.com\\@media.klipy.com/a.gif",
            "https://klipy.com@evil.com/a.gif",
            "https://evil.com#.klipy.com",
            "https://",
        ] {
            assert!(check_gif(url).is_err(), "{url}");
        }
    }

    #[test]
    fn a_voice_note_is_not_a_video() {
        let file = |name: &str, data: &[u8]| Upload { name: name.into(), data: data.to_vec().into() };
        let sound = b"\x1a\x45\xdf\xa3 A_OPUS";
        let film = b"\x1a\x45\xdf\xa3 V_VP8 A_OPUS";
        assert_eq!(media_type(&file("voice-note.webm", sound)).unwrap(), "audio/webm");
        assert_eq!(media_type(&file("film.webm", film)).unwrap(), "video/webm");
        assert_eq!(media_type(&file("voice-note.m4a", b"\0\0\0\x18ftypisom")).unwrap(), "audio/mp4");
        assert_eq!(media_type(&file("film.mp4", b"\0\0\0\x18ftypisom")).unwrap(), "video/mp4");
        assert_eq!(media_type(&file("photo.webm", b"\xff\xd8\xff photo")).unwrap(), "image/jpeg");
        assert!(media_type(&file("note.ogg", b"<script>")).is_err());
        assert!(media_type(&file("page.html", sound)).is_err());
    }

    #[test]
    fn reactions_keep_the_order_in_which_they_came() {
        let reactions = [("b".to_owned(), 1), ("a".to_owned(), 2), ("b".to_owned(), 3)];
        let want = [
            Reactions { emoji: "b".into(), count: 2, user_ids: vec![1, 3] },
            Reactions { emoji: "a".into(), count: 1, user_ids: vec![2] },
        ];
        assert_eq!(group_reactions(reactions), want);
    }

    #[test]
    fn a_long_shared_post_is_cut_between_letters() {
        assert_eq!(shortened("short"), "short");
        assert_eq!(shortened(&"é".repeat(281)), format!("{}…", "é".repeat(280)));
        assert_eq!(check_text(&"é".repeat(5001)).unwrap_err().code, "message_too_long");
        assert_eq!(check_text("  hi  ").unwrap(), "hi");
    }
}
