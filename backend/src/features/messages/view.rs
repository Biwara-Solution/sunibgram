use super::message::read_text;
use crate::{
    app::App,
    features::{
        people,
        posts::{self, visible},
    },
    platform::{error::Result, text},
};
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::PgPool;
use std::collections::HashMap;

/// How much of a shared post a message shows.
const SHARED_MOST: usize = 280;

#[derive(Serialize)]
pub struct Message {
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

pub struct Stored {
    pub(super) chat_id: i64,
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
pub(super) async fn stored(pool: &PgPool, room: i64, before: i64, limit: i64) -> Result<Vec<Stored>> {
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

pub(super) async fn answers(app: &App, viewer: i64, key: &[u8; 32], rows: Vec<Stored>) -> Result<Vec<Message>> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::messages::message::check_text;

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
