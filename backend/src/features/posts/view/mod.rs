pub mod shown;

use super::{
    post::{self, Page, Post, Row, load},
    view::shown::{
        Answer, Author, Community, Inner, Item, MediaItem, MediaView, Meta, OptionView, PollView, Quote, Shown, Stats,
    },
    visible,
};
use crate::{
    app::App,
    features::people::{self, person::Person, show_profile::Faculty},
    platform::{error::Result, text},
};
use chrono::Utc;
use std::collections::{HashMap, HashSet};

/// What a viewer already did with a post and its author.
#[derive(Clone, Copy, Default)]
struct Flags {
    liked: bool,
    saved: bool,
    reposted: bool,
    pinned: bool,
    following: bool,
    /// The author of the first post chose who can reply, and the viewer is not one of them.
    cannot_reply: bool,
    voted: Option<i64>,
}

/// Reads the flags of one page straight from the tables. Every part is a lookup by key, so it is cheaper to
/// ask than to keep a copy of everything a student ever liked.
async fn flags(app: &App, viewer: i64, ids: &[i64]) -> Result<HashMap<i64, Flags>> {
    let rows = sqlx::query!(
        r#"SELECT 'liked' AS "flag!", thread_id AS "id!", NULL::bigint AS choice
            FROM likes WHERE user_id = $1 AND thread_id = ANY($2)
        UNION ALL SELECT 'saved', thread_id, NULL FROM bookmarks WHERE user_id = $1 AND thread_id = ANY($2)
        UNION ALL SELECT 'reposted', original_thread_id, NULL FROM threads
            WHERE user_id = $1 AND type = 'REPOST' AND original_thread_id = ANY($2)
        UNION ALL SELECT 'pinned', pinned_thread_id, NULL FROM users
            WHERE user_id = $1 AND pinned_thread_id = ANY($2)
        UNION ALL SELECT 'following', t.thread_id, NULL FROM threads t
            JOIN follows f ON f.follower_id = $1 AND f.following_id = t.user_id WHERE t.thread_id = ANY($2)
        UNION ALL SELECT 'voted', p.thread_id, v.option_id FROM thread_polls p
            JOIN thread_poll_votes v ON v.poll_id = p.poll_id AND v.user_id = $1 WHERE p.thread_id = ANY($2)
        UNION ALL SELECT 'closed', t.thread_id, NULL FROM threads t
            JOIN threads root ON root.thread_id = COALESCE(t.root_id, t.thread_id)
            WHERE t.thread_id = ANY($2) AND root.reply_permission <> 'EVERYONE' AND root.user_id <> $1 AND NOT (
                EXISTS (SELECT 1 FROM follows f WHERE f.follower_id = root.user_id AND f.following_id = $1)
                AND (root.reply_permission = 'FOLLOWING' OR
                    EXISTS (SELECT 1 FROM follows f WHERE f.follower_id = $1 AND f.following_id = root.user_id)))"#,
        viewer,
        ids
    )
    .fetch_all(&app.read)
    .await?;
    let mut flags: HashMap<i64, Flags> = HashMap::with_capacity(ids.len());
    for row in rows {
        let of = flags.entry(row.id).or_default();
        match row.flag.as_str() {
            "liked" => of.liked = true,
            "saved" => of.saved = true,
            "reposted" => of.reposted = true,
            "pinned" => of.pinned = true,
            "following" => of.following = true,
            "voted" => of.voted = row.choice,
            _ => of.cannot_reply = true,
        }
    }
    Ok(flags)
}

struct Builder<'a> {
    app: &'a App,
    viewer: i64,
    people: HashMap<i64, Person>,
    flags: HashMap<i64, Flags>,
    /// What the posts on the page quote. None when the viewer may not see it.
    quoted: HashMap<i64, Option<Post>>,
}

impl Builder<'_> {
    fn author(&self, id: i64) -> Author {
        let Some(person) = self.people.get(&id) else {
            return Author { id, ..Author::default() };
        };
        Author {
            id,
            name: person.name.clone(),
            username: person.username.clone(),
            avatar_url: self.app.files.url(&person.avatar),
            faculty: person
                .faculty_id
                .zip(person.faculty_name.clone())
                .map(|(faculty_id, faculty_name)| Faculty { faculty_id, faculty_name }),
        }
    }

    fn poll(&self, post: &Post) -> Option<PollView> {
        let poll = post.poll.as_deref()?;
        let options = poll.options.iter().map(|option| OptionView {
            option_id: option.id,
            label: option.label.clone(),
            image_url: self.app.files.url(&option.image),
            vote_count: option.votes,
            percent: match poll.votes {
                0 => 0.0,
                all => (f64::from(option.votes) / f64::from(all) * 1000.0).round() / 10.0,
            },
        });
        Some(PollView {
            poll_id: poll.id,
            question: poll.question.clone(),
            ends_at: text::time(poll.ends_at),
            total_votes: poll.votes,
            expired: poll.ends_at <= Utc::now(),
            user_voted_option_id: self.flags.get(&post.id).and_then(|flags| flags.voted),
            options: options.collect(),
        })
    }

    fn shown(&self, post: &Post, quote: Option<Quote>) -> Shown {
        let stats = if post.is_day_post() && post.user_id != self.viewer {
            Stats::default()
        } else {
            Stats {
                likes: post.likes,
                reposts: post.reposts,
                bookmarks: post.bookmarks,
                comments: post.comments,
                shares: post.shares,
            }
        };
        Shown {
            parent_id: post.parent_id,
            root_id: post.root_id,
            event_id: post.event_id,
            event_name: post.event_name.clone(),
            community: post.community_id.zip(post.community_name.clone()).map(|(id, name)| Community { id, name }),
            author: self.author(post.user_id),
            content: post.content.clone(),
            reply_permission: post.reply_permission.clone(),
            media: media(self.app, post),
            poll: self.poll(post),
            stats,
            created_at: text::time(post.created_at),
            updated_at: text::time(post.updated_at),
            quote,
        }
    }

    fn quote(&self, post: &Post) -> Option<Quote> {
        let id = post.quotes()?;
        let quoted = self.quoted.get(&id);
        let inner = |post: &Post| Box::new(Inner { id: post.id, shown: self.shown(post, None) });
        Some(Quote { id, deleted: quoted.is_none(), post: quoted.and_then(Option::as_ref).map(inner) })
    }

    fn item(&self, row: Row) -> Item {
        let post = row.shown();
        let flags = self.flags.get(&post.id).copied().unwrap_or_default();
        let repost = row.original.is_some().then(|| self.author(row.post.user_id));
        Item {
            kind: row.post.kind.clone(),
            id: row.post.id,
            parent_context: row
                .parent
                .as_ref()
                .map(|parent| Inner { id: parent.id, shown: self.shown(parent, self.quote(parent)) }),
            shown: self.shown(post, self.quote(post)),
            time_ago: text::time_ago(post.created_at),
            action_at: row.action_at.map(text::time),
            reason: row.reason.clone(),
            reposted_at: repost.is_some().then(|| text::time(row.post.created_at)),
            reposted_by_id: repost.as_ref().map(|by| by.id),
            original_thread_id: repost.is_some().then_some(post.id),
            reposted_by_username: repost.as_ref().map(|by| by.username.clone()),
            reposted_by_name: repost.map(|by| by.name),
            is_liked: flags.liked,
            is_bookmarked: flags.saved,
            is_reposted: flags.reposted,
            is_pin: flags.pinned,
            is_following: flags.following,
            cannot_reply: flags.cannot_reply,
            ends_at: post.archived_at.filter(|_| post.is_day_post()).map(text::time),
            archive_rule: row.post.archive_rule.clone().filter(|_| row.post.is_archived()),
            pinned_by_admin: None,
            pinned_by_event_admin: None,
        }
    }
}

pub fn media(app: &App, post: &Post) -> Vec<MediaView> {
    post.media
        .iter()
        .map(|media| MediaView {
            media_id: media.id,
            url: if media.gif.is_empty() { app.files.url(&media.name) } else { media.gif.clone() },
            width: media.width,
            height: media.height,
        })
        .collect()
}

/// Loads what the posts on a page quote, as this viewer may see it. A missing one was deleted.
async fn quoted(app: &App, viewer: i64, rows: &[Row]) -> Result<HashMap<i64, Option<Post>>> {
    let ids: Vec<i64> = rows
        .iter()
        .flat_map(|row| [Some(row.shown()), row.parent.as_ref()])
        .flatten()
        .filter_map(Post::quotes)
        .collect();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let (posts, visible) = tokio::try_join!(load(app, &ids), visible::among(app, viewer, &ids))?;
    Ok(posts.into_iter().map(|(id, post)| (id, visible.contains(&id).then_some(post))).collect())
}

pub async fn items(app: &App, viewer: i64, rows: Vec<Row>) -> Result<Vec<Item>> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let quoted = quoted(app, viewer, &rows).await?;
    let mut posts = HashSet::new();
    let mut authors = Vec::new();
    for post in rows
        .iter()
        .flat_map(|row| [Some(&row.post), row.original.as_ref(), row.parent.as_ref()])
        .flatten()
        .chain(quoted.values().flatten())
    {
        posts.insert(post.id);
        authors.push(post.user_id);
    }
    let posts: Vec<i64> = posts.into_iter().collect();
    let (people, flags) = tokio::try_join!(people::load(app, &authors), flags(app, viewer, &posts))?;
    let builder = Builder { app, viewer, people, flags, quoted };
    Ok(rows.into_iter().map(|row| builder.item(row)).collect())
}

pub async fn page(app: &App, viewer: i64, page: Page) -> Result<Answer> {
    let meta = Meta { next_cursor: page.next, last_id: None };
    Ok(Answer { data: items(app, viewer, page.rows).await?, meta })
}

/// One post, as this viewer may see it.
pub async fn one(app: &App, viewer: i64, id: i64) -> Result<Item> {
    let row = row(app, viewer, id).await?;
    Ok(items(app, viewer, vec![row]).await?.remove(0))
}

/// One post for a list, or "not found" when the viewer may not see it.
pub async fn row(app: &App, viewer: i64, id: i64) -> Result<Row> {
    if !visible::can_see(app, viewer, id).await? {
        return Err(post::post_not_found());
    }
    let post = post::find(app, id).await?;
    let original = match post.original_id.filter(|_| post.is_repost()) {
        Some(original) => Some(post::find(app, original).await?),
        None => None,
    };
    Ok(Row { post, original, parent: None, action_at: None, reason: None })
}

/// Only the photos and videos of a page, for grids.
pub fn media_page(app: &App, page: Page) -> Answer<MediaItem> {
    let data = page.rows.iter().map(|row| MediaItem { thread_id: row.post.id, media: media(app, &row.post) });
    Answer { data: data.collect(), meta: Meta { next_cursor: page.next, last_id: None } }
}

/// Shows a pinned post once: on top of the first page, and nowhere else in the list. It says whether the
/// first row of the page is that post now.
pub async fn pin_first(app: &App, viewer: i64, page: &mut Page, pinned: Option<i64>, first_page: bool) -> bool {
    let Some(pinned) = pinned else { return false };
    page.rows.retain(|row| row.post.id != pinned);
    if !first_page {
        return false;
    }
    match row(app, viewer, pinned).await {
        Ok(row) => {
            page.rows.insert(0, row);
            true
        }
        Err(_) => false,
    }
}
