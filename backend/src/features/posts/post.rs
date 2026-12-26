use super::for_you::rank;
use crate::{
    app::App,
    platform::{
        cache::{USUAL, found},
        error::{Error, Result, forbidden, not_found},
    },
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{AssertSqlSafe, PgConnection, types::Json};
use std::collections::HashMap;
use uuid::Uuid;

pub const POST: &str = "POST";

pub const REPLY: &str = "REPLY";

pub const REPOST: &str = "REPOST";

/// A post as every list needs it. The cache keeps it for everyone, so nothing in it depends on who looks.
/// The author is only an id: names and photos have their own copy, see [`crate::people::Person`].
#[derive(Clone, Serialize, Deserialize)]
pub struct Post {
    pub id: i64,
    pub user_id: i64,
    /// [`POST`], [`REPLY`] or [`REPOST`].
    pub kind: String,
    pub content: String,
    pub reply_permission: String,
    pub parent_id: Option<i64>,
    pub root_id: Option<i64>,
    /// What a repost shows, or what a quote shows under its own words.
    pub original_id: Option<i64>,
    pub community_id: Option<i64>,
    pub community_name: Option<String>,
    pub event_id: Option<Uuid>,
    pub event_name: Option<String>,
    pub likes: i32,
    pub reposts: i32,
    pub bookmarks: i32,
    pub comments: i32,
    pub shares: i32,
    pub archived_at: Option<DateTime<Utc>>,
    pub archive_rule: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub media: Json<Vec<Media>>,
    pub poll: Option<Json<Poll>>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Media {
    pub id: i64,
    /// The file in storage. Empty for a GIF, which has an address at KLIPY.
    pub name: String,
    pub gif: String,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Poll {
    pub id: i64,
    pub question: String,
    pub ends_at: DateTime<Utc>,
    pub votes: i32,
    pub options: Vec<PollOption>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct PollOption {
    pub id: i64,
    pub label: String,
    pub image: String,
    pub votes: i32,
}

impl Post {
    pub fn is_repost(&self) -> bool {
        self.kind == REPOST
    }

    /// The post that this one shows under its own words. It can be gone.
    pub fn quotes(&self) -> Option<i64> {
        self.original_id.filter(|_| !self.is_repost())
    }

    pub fn is_archived(&self) -> bool {
        self.archived_at.is_some_and(|at| at <= Utc::now())
    }

    /// The post is, or was, up for 24 hours. Only its author sees the numbers, and replies go to the author
    /// as a message.
    pub fn is_day_post(&self) -> bool {
        self.archive_rule.as_deref() == Some("day")
    }
}

/// One line of a list.
pub struct Row {
    pub post: Post,
    /// The post behind a repost.
    pub original: Option<Post>,
    /// The post that a reply answers, when it is still there.
    pub parent: Option<Post>,
    /// When the viewer liked or saved it, in lists of those.
    pub action_at: Option<DateTime<Utc>>,
    pub reason: Option<rank::Reason>,
}

impl Row {
    /// The post itself, or the one that a repost shows.
    pub fn shown(&self) -> &Post {
        self.original.as_ref().unwrap_or(&self.post)
    }
}

#[derive(Default)]
pub struct Page {
    pub rows: Vec<Row>,
    /// Where the next page starts. None at the end.
    pub next: Option<String>,
}

pub fn post_not_found() -> Error {
    not_found("post_not_found", "thread not found")
}

fn key(id: i64) -> String {
    format!("post:{id}")
}

/// Reads posts from the cache and fills the gaps from the database. It does not ask who may see them.
pub async fn load(app: &App, ids: &[i64]) -> Result<HashMap<i64, Post>> {
    let mut ids = ids.to_vec();
    ids.sort_unstable();
    ids.dedup();
    let (copies, ticket) = app.cache.look::<Post>(&ids.iter().map(|id| key(*id)).collect::<Vec<_>>()).await;
    let mut posts = found(&ids, copies);
    let missing: Vec<i64> = ids.into_iter().filter(|id| !posts.contains_key(id)).collect();
    if !missing.is_empty() {
        let read = read(app, &missing).await?;
        app.cache.fill(&ticket, read.iter().map(|post| (key(post.id), post)), USUAL).await;
        posts.extend(read.into_iter().map(|post| (post.id, post)));
    }
    Ok(posts)
}

async fn read(app: &App, ids: &[i64]) -> Result<Vec<Post>> {
    Ok(sqlx::query_as!(
        Post,
        r#"SELECT t.thread_id AS "id!", t.user_id AS "user_id!", t.type AS "kind!", t.content AS "content!",
            t.reply_permission AS "reply_permission!", t.parent_id, t.root_id, t.original_thread_id AS original_id,
            t.community_id, c.name AS "community_name?", t.event_id, e.title AS "event_name?",
            t.like_count AS "likes!", t.repost_count AS "reposts!", t.bookmark_count AS "bookmarks!",
            t.comment_count AS "comments!", t.share_count AS "shares!", t.archived_at, t.archive_rule,
            t.created_at AS "created_at!", t.updated_at AS "updated_at!",
            (SELECT COALESCE(json_agg(json_build_object('id', m.media_id, 'name', m.object_name, 'gif', m.gif_url,
                    'width', m.width, 'height', m.height) ORDER BY m.media_id), '[]')
                FROM thread_media m WHERE m.thread_id = t.thread_id) AS "media!: Json<Vec<Media>>",
            (SELECT json_build_object('id', p.poll_id, 'question', p.question, 'ends_at', p.ends_at,
                    'votes', p.total_votes, 'options', (SELECT json_agg(json_build_object('id', o.option_id,
                        'label', o.label, 'image', o.object_name, 'votes', o.vote_count) ORDER BY o.position)
                        FROM thread_poll_options o WHERE o.poll_id = p.poll_id))
                FROM thread_polls p WHERE p.thread_id = t.thread_id) AS "poll: Json<Poll>"
        FROM threads t
        LEFT JOIN communities c ON c.community_id = t.community_id
        LEFT JOIN events e ON e.id = t.event_id
        WHERE t.thread_id = ANY($1)"#,
        ids
    )
    .fetch_all(&app.read)
    .await?)
}

/// One post, without asking who may see it.
pub async fn find(app: &App, id: i64) -> Result<Post> {
    load(app, &[id]).await?.remove(&id).ok_or_else(post_not_found)
}

/// After a change of anything that [`Post`] shows, also a number.
pub async fn forget(app: &App, ids: &[i64]) {
    app.cache.forget(&ids.iter().map(|id| key(*id)).collect::<Vec<_>>()).await;
}

/// The newest posts of a community, for [`forget`] when its name changes. Older ones correct themselves
/// within minutes. Before a delete, because afterwards they cannot be found.
pub async fn newest_in_community(app: &App, community: i64) -> Result<Vec<i64>> {
    Ok(sqlx::query_scalar!(
        "SELECT thread_id FROM threads WHERE community_id = $1 ORDER BY created_at DESC, thread_id DESC LIMIT 500",
        community
    )
    .fetch_all(&app.write)
    .await?)
}

/// The same for a campus event.
pub async fn newest_of_event(app: &App, event: Uuid) -> Result<Vec<i64>> {
    Ok(sqlx::query_scalar!(
        "SELECT thread_id FROM threads WHERE event_id = $1 ORDER BY thread_id DESC LIMIT 500",
        event
    )
    .fetch_all(&app.write)
    .await?)
}

/// The post behind a repost, or the post itself. It does not ask who may see it: taking back a like must
/// also work when the author made the account private.
pub(super) async fn behind(app: &App, id: i64) -> Result<i64> {
    let post = find(app, id).await?;
    Ok(post.original_id.filter(|_| post.is_repost()).unwrap_or(id))
}

/// Makes others who change a counter of this post wait until the change ends. Call it before you insert or delete a
/// row that points to the post: when one locks the row first and another the post, both wait for each other
/// and one is refused. A new row takes a shared lock on the post, and when hundreds like one post at the
/// same moment, everyone who reads the post has to look through the list of all these locks.
pub async fn hold(change: &mut PgConnection, id: i64) -> Result<()> {
    sqlx::query_scalar!("SELECT thread_id FROM threads WHERE thread_id = $1 FOR NO KEY UPDATE", id)
        .fetch_optional(change)
        .await?
        .ok_or_else(post_not_found)?;
    Ok(())
}

/// Adds to a counter of a post. Until the change ends, everyone else who likes or answers the post waits.
pub async fn add_to(change: &mut PgConnection, column: &'static str, id: i64, by: i32) -> Result<()> {
    let add = format!("UPDATE threads SET {column} = GREATEST({column} + $2, 0) WHERE thread_id = $1");
    sqlx::query(AssertSqlSafe(add)).bind(id).bind(by).execute(change).await?;
    Ok(())
}

fn not_yours() -> Error {
    forbidden("not_yours", "forbidden")
}

pub async fn find_own(app: &App, me: i64, id: i64) -> Result<Post> {
    let post = find(app, id).await?;
    if post.user_id == me { Ok(post) } else { Err(not_yours()) }
}
