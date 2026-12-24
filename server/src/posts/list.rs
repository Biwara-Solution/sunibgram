//! Lists of posts. All of them come from one query, so every list follows the same rules about who may see
//! what.

use std::{collections::HashMap, sync::LazyLock};

use axum::{Json, Router, extract::State, routing::get};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{AssertSqlSafe, Postgres, QueryBuilder};
use uuid::Uuid;

use super::{
    POST, Page, Post, REPLY, REPOST, Row, load,
    rank::{MOST_SEEN, Reason},
    view::{self, Answer, Item, MediaItem},
    visible,
};
use crate::{
    app::App,
    core::{
        cache::MINUTE,
        db::{cursor, for_viewer, invalid_cursor, like, read_cursor},
        error::{Error, Result, forbidden, invalid, not_found},
        http::{Cursor, Me, Path, Query},
    },
    people,
};

const TOP_MOST: usize = 500;
// shortcut: Top ranks the newest 1,000 matches. Raise it, or store a score per post, when people miss older
// popular posts.
const TOP_POOL: usize = 1000;
/// Above this many followed people, walking through the newest posts finds enough of them sooner.
const MANY_OWNERS: i64 = 500;

const ENGAGEMENT: &str = "threads.like_count + 3 * threads.comment_count + 5 * threads.repost_count \
    + 4 * threads.bookmark_count + 2 * threads.share_count";

pub const NOT_HIDDEN: &str = "NOT EXISTS (SELECT 1 FROM post_hidden h
    WHERE h.user_id = $1 AND h.thread_id IN (threads.thread_id, threads.original_thread_id))";

/// Drops posts marked Not interested and posts already seen three times.
pub static WANTED: LazyLock<String> = LazyLock::new(|| {
    format!(
        "({NOT_HIDDEN} AND NOT EXISTS (SELECT 1 FROM post_seen s WHERE s.user_id = $1 AND s.times >= {MOST_SEEN}
            AND s.thread_id =
                CASE WHEN threads.type = 'REPOST' THEN threads.original_thread_id ELSE threads.thread_id END))"
    )
});

#[derive(Clone, Copy, Default, PartialEq, Serialize)]
pub enum Sort {
    #[default]
    Recent,
    /// Most reactions first.
    Top,
    /// Most likes first.
    Likes,
}

/// Which posts are in a list. What is not set does not matter.
#[derive(Clone, Default, Serialize)]
pub struct Filter {
    pub sort: Sort,
    pub author: Option<i64>,
    /// Part of what people type in Search: `from:name`.
    pub username: Option<String>,
    pub not_author: Option<i64>,
    pub parent: Option<i64>,
    pub quote_of: Option<i64>,
    pub community: Option<i64>,
    pub event: Option<Uuid>,
    pub faculty: Option<i64>,
    /// By people the viewer follows.
    pub following: bool,
    pub my_communities: bool,
    pub liked: bool,
    pub saved: bool,
    pub collection: Option<i64>,
    /// The archive of the viewer.
    pub archived: bool,
    pub kinds: Vec<&'static str>,
    pub has_media: bool,
    pub days: Option<i32>,
    pub words: String,
    /// Posts with one of these words, or by one of these people.
    pub topics: Vec<String>,
    pub or_by: Vec<i64>,
    /// Not hidden, and not seen too often.
    pub wanted: bool,
    pub seen_often: bool,
}

/// A post of a list before it is loaded.
#[derive(sqlx::FromRow)]
pub struct Found {
    pub thread_id: i64,
    pub parent_id: Option<i64>,
    pub original_thread_id: Option<i64>,
    #[sqlx(default)]
    pub at: Option<DateTime<Utc>>,
}

/// Whose posts a list shows, when it follows people or communities.
struct Owners {
    all: &'static str,
    member: &'static str,
    /// The column in threads.
    owner: &'static str,
}

const FOLLOWED: Owners =
    Owners { all: "SELECT following_id FROM follows WHERE follower_id = $1", member: "following_id", owner: "user_id" };
const JOINED: Owners = Owners {
    all: "SELECT community_id FROM community_members WHERE user_id = $1",
    member: "community_members.community_id",
    owner: "community_id",
};

impl Filter {
    fn owners(&self) -> Option<Owners> {
        if self.following {
            Some(FOLLOWED)
        } else if self.my_communities {
            Some(JOINED)
        } else {
            None
        }
    }

    /// The table whose created_at orders the list.
    fn orders(&self) -> &'static str {
        if self.collection.is_some() {
            "item"
        } else if self.liked {
            "likes"
        } else if self.saved {
            "bookmarks"
        } else {
            "threads"
        }
    }

    /// Writes FROM and WHERE, without the owners.
    fn write(&self, query: &mut QueryBuilder<Postgres>) {
        query.push(match self.orders() {
            "item" => " FROM threads JOIN bookmark_collection_items item ON item.thread_id = threads.thread_id",
            "likes" => " FROM threads JOIN likes ON likes.thread_id = threads.thread_id AND likes.user_id = $1",
            "bookmarks" => {
                " FROM threads JOIN bookmarks ON bookmarks.thread_id = threads.thread_id AND bookmarks.user_id = $1"
            }
            _ => " FROM threads",
        });
        query.push(" WHERE true");
        if let Some(collection) = self.collection {
            query.push(" AND item.collection_id = ").push_bind(collection);
        }
        for (column, value) in [("user_id", self.author), ("parent_id", self.parent), ("community_id", self.community)]
        {
            if let Some(value) = value {
                query.push(format!(" AND threads.{column} = ")).push_bind(value);
            }
        }
        if self.archived {
            query.push(" AND threads.user_id = $1 AND threads.type = 'POST' AND threads.archived_at <= now()");
        }
        if let Some(username) = &self.username {
            query
                .push(" AND threads.user_id IN (SELECT user_id FROM users WHERE lower(user_name) = lower(")
                .push_bind(username.clone())
                .push("))");
        }
        if let Some(days) = self.days {
            query.push(" AND threads.created_at > now() - make_interval(days => ").push_bind(days).push(")");
        }
        if let Some(other) = self.not_author {
            query.push(" AND threads.user_id <> ").push_bind(other);
        }
        if let Some(quoted) = self.quote_of {
            query.push(" AND threads.type <> 'REPOST' AND threads.original_thread_id = ").push_bind(quoted);
        }
        if let Some(faculty) = self.faculty {
            query
                .push(" AND threads.user_id IN (SELECT user_id FROM users WHERE faculty_id = ")
                .push_bind(faculty)
                .push(")");
        }
        if let Some(event) = self.event {
            // Posts of the event, plus replies to them and reposts of them.
            query.push(" AND threads.thread_id IN (WITH tagged AS (SELECT thread_id FROM threads WHERE event_id = ");
            query.push_bind(event).push(
                ") SELECT thread_id FROM tagged
                UNION SELECT t.thread_id FROM threads t JOIN tagged ON t.root_id = tagged.thread_id
                UNION SELECT t.thread_id FROM threads t
                    JOIN tagged ON t.original_thread_id = tagged.thread_id AND t.type = 'REPOST')",
            );
        }
        if self.has_media {
            query.push(" AND EXISTS (SELECT 1 FROM thread_media m WHERE m.thread_id = threads.thread_id)");
        }
        if self.wanted {
            query.push(" AND ").push(WANTED.as_str());
        }
        if self.seen_often {
            query.push(format!(
                " AND {NOT_HIDDEN} AND threads.thread_id IN
                    (SELECT thread_id FROM post_seen WHERE user_id = $1 AND times >= {MOST_SEEN})"
            ));
        }
        if !self.kinds.is_empty() {
            query.push(" AND threads.type = ANY(").push_bind(self.kinds.clone()).push(")");
        }
        if !self.topics.is_empty() || !self.or_by.is_empty() {
            query.push(" AND (threads.user_id = ANY(").push_bind(self.or_by.clone()).push(")");
            if !self.topics.is_empty() {
                query.push(" OR threads.type <> 'REPOST' AND threads.content ~* ").push_bind(whole_words(&self.topics));
            }
            query.push(")");
        }
        if !self.words.is_empty() {
            query.push(" AND threads.type <> 'REPOST' AND threads.content ILIKE ").push_bind(like(&self.words));
        }
    }

    /// A search reads other posts for every word, so a saved plan for the last word is no use.
    fn is_search(&self) -> bool {
        !self.words.is_empty() || !self.topics.is_empty()
    }
}

/// Matches whole words, so the topic "lab" does not find "label".
fn whole_words(words: &[String]) -> String {
    // A space or an ASCII sign. The text index works only with a short list like this one: with "anything but
    // a letter" a rare word reads every post. So a word beside an emoji is not found.
    const AROUND: &str = r#"[ \n\t\r#(.,?!:;)"'/@*+=~&%$<>{}|`^\\\-\[\]]"#;
    let words: Vec<String> = words.iter().map(|word| regex::escape(word)).collect();
    format!("(^|{AROUND})({})($|{AROUND})", words.join("|"))
}

fn only_visible() -> String {
    format!(" AND {} AND {}", *visible::VISIBLE, *visible::PARENT_VISIBLE)
}

/// One page of posts that the viewer may see. Recent lists continue after the last post of the page before,
/// so new posts never shift or repeat rows. Top lists walk through a ranked list that all viewers share for
/// a minute.
pub async fn list(app: &App, viewer: i64, filter: Filter, at: &str, limit: usize) -> Result<Page> {
    if filter.sort == Sort::Recent {
        return recent(app, viewer, &filter, &[], at, limit).await;
    }
    let ids = top(app, viewer, &filter).await?;
    let from = if at.is_empty() { 0 } else { at.parse().map_err(|_| invalid_cursor())? };
    let (mut page, next) = page_of(app, viewer, &ids, from, limit).await?;
    page.next = (next < ids.len()).then(|| next.to_string());
    Ok(page)
}

/// A recent list without the posts in `skip`.
pub async fn recent(app: &App, viewer: i64, filter: &Filter, skip: &[i64], at: &str, limit: usize) -> Result<Page> {
    let after = if at.is_empty() { None } else { Some(read_cursor(at)?) };
    // Following and My communities read the newest posts of each owner through the index. Walking through
    // everyone's posts to find them takes five times longer, unless there are many owners.
    let owners = filter.owners();
    let many = match &owners {
        Some(owners) => {
            sqlx::query_scalar(AssertSqlSafe(format!("SELECT EXISTS ({} OFFSET {MANY_OWNERS})", owners.all)))
                .bind(viewer)
                .fetch_one(&app.read)
                .await?
        }
        None => false,
    };
    let orders = filter.orders();
    let newest = |query: &mut QueryBuilder<Postgres>, visible: bool, limit: usize| {
        query.push(format!(
            "SELECT threads.thread_id, threads.parent_id, threads.original_thread_id, {orders}.created_at AS at"
        ));
        filter.write(query);
        if let Some(Owners { all, member, owner }) = &owners {
            if many {
                // OFFSET 0 keeps the check per post, so the newest posts are read first.
                query.push(format!(" AND EXISTS ({all} AND {member} = threads.{owner} OFFSET 0)"));
            } else {
                query.push(format!(" AND threads.{owner} = owner.id"));
            }
        }
        if !skip.is_empty() {
            query.push(" AND threads.thread_id <> ALL(").push_bind(skip.to_vec()).push(")");
        }
        if let Some((time, id)) = after {
            query.push(format!(" AND ({orders}.created_at, {orders}.thread_id) < ("));
            query.push_bind(time).push(", ").push_bind(id).push(")");
        }
        if visible {
            query.push(only_visible());
        }
        query.push(format!(" ORDER BY {orders}.created_at DESC, {orders}.thread_id DESC LIMIT {limit}"));
    };
    let of_owners = |query: &mut QueryBuilder<Postgres>, visible: bool, limit: usize| {
        let all = owners.as_ref().map_or("", |owners| owners.all);
        query.push(format!("SELECT post.* FROM ({all}) AS owner (id) CROSS JOIN LATERAL ("));
        newest(query, visible, limit);
        query.push(format!(") AS post ORDER BY at DESC, thread_id DESC LIMIT {limit}"));
    };

    let each = owners.is_some() && !many;
    let mut rows: Vec<Found> = Vec::new();
    let mut complete = false;
    if each {
        // Who may see a post is the expensive part, so it is asked for the newest posts of all owners
        // together and not for a page of each. That is exact unless too many of them are hidden.
        #[derive(sqlx::FromRow)]
        struct Pooled {
            #[sqlx(flatten)]
            found: Found,
            size: i64,
        }
        let pool = 2 * (limit + 1);
        let mut query = for_viewer(viewer, "SELECT pool.* FROM (SELECT *, count(*) OVER () AS size FROM (");
        of_owners(&mut query, false, pool);
        query.push(") AS newest) AS pool JOIN threads ON threads.thread_id = pool.thread_id WHERE true");
        query.push(only_visible());
        query.push(format!(" ORDER BY pool.at DESC, pool.thread_id DESC LIMIT {}", limit + 1));
        let found: Vec<Pooled> = query.build_query_as().fetch_all(&app.read).await?;
        complete = found.len() > limit || found.first().is_some_and(|first| first.size < pool as i64);
        rows = found.into_iter().map(|row| row.found).collect();
    }
    if !complete {
        let mut query = for_viewer(viewer, "");
        // The archive holds only posts of the viewer, and the rules hide archived posts.
        let visible = !filter.archived;
        if each {
            of_owners(&mut query, visible, limit + 1);
        } else {
            newest(&mut query, visible, limit + 1);
        }
        rows = query.build_query_as().persistent(!filter.is_search()).fetch_all(&app.read).await?;
    }
    let mut next = None;
    if rows.len() > limit {
        rows.truncate(limit);
        next = rows.last().and_then(|last| Some(cursor(last.at?, last.thread_id)));
    }
    let acted = orders != "threads";
    let times: HashMap<i64, Option<DateTime<Utc>>> = rows.iter().map(|row| (row.thread_id, row.at)).collect();
    let mut rows = rows_of(app, rows).await?;
    if acted {
        for row in &mut rows {
            row.action_at = times.get(&row.post.id).copied().flatten();
        }
    }
    Ok(Page { rows, next })
}

/// Ranks the newest matches by reactions. Reposts are left out: the post behind them already carries their
/// count.
async fn top(app: &App, viewer: i64, filter: &Filter) -> Result<Vec<i64>> {
    let read = async || {
        let score = if filter.sort == Sort::Likes { "threads.like_count" } else { ENGAGEMENT };
        let mut query = for_viewer(
            viewer,
            format!("SELECT thread_id FROM (SELECT threads.thread_id, threads.created_at, {score} AS score"),
        );
        filter.write(&mut query);
        if let Some(Owners { all, owner, .. }) = filter.owners() {
            query.push(format!(" AND threads.{owner} IN ({all})"));
        }
        query.push(format!(
            " AND threads.type <> 'REPOST' ORDER BY threads.created_at DESC, threads.thread_id DESC LIMIT {TOP_POOL}
            ) AS newest ORDER BY score DESC, created_at DESC, thread_id DESC LIMIT {TOP_MOST}"
        ));
        let ids = query.build_query_scalar().persistent(!filter.is_search()).fetch_all(&app.read).await?;
        Ok::<Vec<i64>, Error>(ids)
    };
    // Replies are few and people look for their own right after sending it.
    if filter.parent.is_some() {
        return read().await;
    }
    let mine = filter.following || filter.my_communities || filter.liked || filter.saved;
    let key = format!(
        "posts:top:{}:{}",
        if mine { viewer } else { 0 },
        serde_json::to_string(filter).expect("a filter is plain data")
    );
    app.cache.shared_list(&key, MINUTE, read).await
}

/// Reads a page from an ordered list of ids, and skips posts that are gone or that the viewer may not see.
/// It also returns the place in the list where the next page starts.
pub async fn page_of(app: &App, viewer: i64, ids: &[i64], mut from: usize, limit: usize) -> Result<(Page, usize)> {
    static VISIBLE_NOW: LazyLock<String> = LazyLock::new(|| {
        format!(
            "SELECT threads.thread_id, threads.parent_id, threads.original_thread_id FROM threads
            WHERE threads.thread_id = ANY($2){}",
            only_visible()
        )
    });
    let mut picked = Vec::with_capacity(limit);
    while from < ids.len() && picked.len() < limit {
        let chunk = &ids[from..ids.len().min(from + limit)];
        let found: Vec<Found> =
            sqlx::query_as(AssertSqlSafe(VISIBLE_NOW.as_str())).bind(viewer).bind(chunk).fetch_all(&app.read).await?;
        let mut found: HashMap<i64, Found> = found.into_iter().map(|row| (row.thread_id, row)).collect();
        for id in chunk {
            if picked.len() == limit {
                break;
            }
            from += 1;
            picked.extend(found.remove(id));
        }
    }
    Ok((Page { rows: rows_of(app, picked).await?, next: None }, from))
}

/// Loads the posts, the posts they answer and the posts they repost in one step.
pub async fn rows_of(app: &App, found: Vec<Found>) -> Result<Vec<Row>> {
    let ids: Vec<i64> =
        found.iter().flat_map(|row| [Some(row.thread_id), row.parent_id, row.original_thread_id]).flatten().collect();
    let posts: HashMap<i64, Post> = load(app, &ids).await?;
    let rows = found.into_iter().filter_map(|row| {
        let post = posts.get(&row.thread_id)?.clone();
        let original = match post.original_id.filter(|_| post.is_repost()) {
            Some(original) => Some(posts.get(&original)?.clone()),
            None => None,
        };
        let parent = row.parent_id.and_then(|parent| posts.get(&parent)).cloned();
        Some(Row { post, original, parent, action_at: None, reason: None::<Reason> })
    });
    Ok(rows.collect())
}

/// How many posts of a list the viewer may see.
pub async fn count(app: &App, viewer: i64, filter: &Filter) -> Result<i64> {
    let mut query = for_viewer(viewer, "SELECT count(*)");
    filter.write(&mut query);
    query.push(only_visible());
    Ok(query.build_query_scalar().fetch_one(&app.read).await?)
}

/// Says why a list of a community is closed, so the app does not show it as empty.
pub async fn may_read_community(app: &App, viewer: i64, community: i64) -> Result<()> {
    let open = sqlx::query_scalar!(
        r#"SELECT visibility = 'PUBLIC' OR EXISTS (SELECT 1 FROM community_members m
            WHERE m.community_id = c.community_id AND m.user_id = $2) AS "open!"
        FROM communities c WHERE c.community_id = $1"#,
        community,
        viewer
    )
    .fetch_optional(&app.read)
    .await?;
    match open {
        Some(true) => Ok(()),
        Some(false) => Err(forbidden("members_only", "forbidden")),
        None => Err(not_found("community_not_found", "community not found")),
    }
}

// Routes ----------------------------------------------------------------------------------------

pub fn routes() -> Router<App> {
    Router::new()
        .route("/threads/following", get(following))
        .route("/threads/faculty", get(faculty))
        .route("/threads/user/{id}", get(by_user))
        .route("/threads/user/{id}/media", get(media_by_user))
        .route("/threads/user/{id}/replies", get(replies_by_user))
        .route("/threads/user/{id}/reposts", get(reposts_by_user))
        .route("/threads/{id}", get(one))
        .route("/threads/{id}/chain", get(chain))
        .route("/threads/{id}/quotes", get(quotes))
        .route("/likes", get(liked))
        .route("/bookmarks", get(saved))
}

/// Answers with one page of a list.
pub async fn answer(app: &App, viewer: i64, filter: Filter, at: &Cursor) -> Result<Json<Answer>> {
    let page = list(app, viewer, filter, at.at(), at.limit()).await?;
    Ok(Json(view::page(app, viewer, page).await?))
}

async fn following(State(app): State<App>, me: Me, Query(at): Query<Cursor>) -> Result<Json<Answer>> {
    answer(&app, me.id, Filter { following: true, ..Filter::default() }, &at).await
}

async fn liked(State(app): State<App>, me: Me, Query(at): Query<Cursor>) -> Result<Json<Answer>> {
    answer(&app, me.id, Filter { liked: true, ..Filter::default() }, &at).await
}

async fn saved(State(app): State<App>, me: Me, Query(at): Query<Cursor>) -> Result<Json<Answer>> {
    answer(&app, me.id, Filter { saved: true, ..Filter::default() }, &at).await
}

#[derive(Deserialize)]
struct OfFaculty {
    faculty_id: Option<i64>,
}

async fn faculty(
    State(app): State<App>,
    me: Me,
    Query(asked): Query<OfFaculty>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer>> {
    let mine = people::load(&app, &[me.id]).await?.remove(&me.id).and_then(|person| person.faculty_id);
    let Some(mine) = mine else { return Err(invalid("faculty_not_found", "faculty not found")) };
    if asked.faculty_id.is_some_and(|asked| asked != mine) {
        return Err(forbidden("other_faculty", "forbidden"));
    }
    answer(&app, me.id, Filter { faculty: Some(mine), kinds: vec![POST, REPOST], ..Filter::default() }, &at).await
}

fn by(author: i64, kind: &'static str) -> Filter {
    Filter { author: Some(author), kinds: vec![kind], ..Filter::default() }
}

async fn by_user(
    State(app): State<App>,
    me: Me,
    Path(user): Path<i64>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer>> {
    people::may_see(&app, me.id, user).await?;
    let mut page = list(&app, me.id, by(user, POST), at.at(), at.limit()).await?;
    let pinned = sqlx::query_scalar!("SELECT pinned_thread_id FROM users WHERE user_id = $1", user)
        .fetch_optional(&app.read)
        .await?
        .flatten();
    let shows_pin = view::pin_first(&app, me.id, &mut page, pinned, at.is_first()).await;
    let mut answer = view::page(&app, me.id, page).await?;
    if shows_pin {
        answer.data[0].is_pin = true;
    }
    Ok(Json(answer))
}

async fn replies_by_user(
    State(app): State<App>,
    me: Me,
    Path(user): Path<i64>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer>> {
    people::may_see(&app, me.id, user).await?;
    answer(&app, me.id, by(user, REPLY), &at).await
}

async fn reposts_by_user(
    State(app): State<App>,
    me: Me,
    Path(user): Path<i64>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer>> {
    people::may_see(&app, me.id, user).await?;
    answer(&app, me.id, by(user, REPOST), &at).await
}

async fn media_by_user(
    State(app): State<App>,
    me: Me,
    Path(user): Path<i64>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer<MediaItem>>> {
    people::may_see(&app, me.id, user).await?;
    let filter = Filter { author: Some(user), has_media: true, ..Filter::default() };
    Ok(Json(view::media_page(&app, list(&app, me.id, filter, at.at(), at.limit()).await?)))
}

async fn one(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Item>> {
    Ok(Json(view::one(&app, me.id, id).await?))
}

async fn quotes(State(app): State<App>, me: Me, Path(id): Path<i64>, Query(at): Query<Cursor>) -> Result<Json<Answer>> {
    let post = visible::find_visible(&app, me.id, id).await?;
    answer(&app, me.id, Filter { quote_of: Some(post.id), ..Filter::default() }, &at).await
}

#[derive(Deserialize)]
struct ChainSort {
    #[serde(default)]
    sort: String,
}

/// An open post. The first page holds the posts it answers, the post, what its author added below it, and
/// the first replies by others. Later pages hold more replies.
async fn chain(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Query(asked): Query<ChainSort>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer>> {
    let post = match visible::find_visible(&app, me.id, id).await {
        Err(error) if error.is("post_not_found") => return Err(visible::why_hidden(&app, me.id, id).await?),
        post => post?,
    };
    let sort = if asked.sort == "recent" { Sort::Recent } else { Sort::Top };
    let filter = Filter { parent: Some(post.id), not_author: Some(post.user_id), sort, ..Filter::default() };
    let mut page = list(&app, me.id, filter, at.at(), at.limit()).await?;
    if at.is_first() {
        let mut rows = around(&app, me.id, post.id).await?;
        rows.append(&mut page.rows);
        page.rows = rows;
    }
    Ok(Json(view::page(&app, me.id, page).await?))
}

/// What surrounds an open post, in reading order: the posts it answers, the post, and the posts its author
/// added below it.
async fn around(app: &App, viewer: i64, id: i64) -> Result<Vec<Row>> {
    static AROUND: LazyLock<String> = LazyLock::new(|| {
        format!(
            "WITH RECURSIVE above AS (
                SELECT thread_id, parent_id, 0 AS depth FROM threads WHERE thread_id = $2
                UNION ALL
                SELECT t.thread_id, t.parent_id, above.depth + 1
                FROM threads t JOIN above ON t.thread_id = above.parent_id WHERE above.depth < 100
            ), below AS (
                SELECT thread_id, user_id, 0 AS depth, created_at FROM threads WHERE thread_id = $2
                UNION ALL
                SELECT t.thread_id, t.user_id, below.depth + 1, t.created_at
                FROM threads t JOIN below ON t.parent_id = below.thread_id AND t.user_id = below.user_id
                WHERE below.depth < 100
            )
            SELECT threads.thread_id, threads.parent_id, threads.original_thread_id FROM (
                SELECT thread_id, -depth AS place, NULL::timestamptz AS made FROM above
                UNION ALL
                (SELECT thread_id, depth, created_at FROM below WHERE depth > 0 ORDER BY depth, created_at LIMIT 100)
            ) around JOIN threads ON threads.thread_id = around.thread_id
            WHERE {} ORDER BY place, made",
            *visible::VISIBLE
        )
    });
    let mut found: Vec<Found> =
        sqlx::query_as(AssertSqlSafe(AROUND.as_str())).bind(viewer).bind(id).fetch_all(&app.read).await?;
    // A reply stays readable when the post it answers is gone.
    let ids: Vec<i64> = found.iter().map(|row| row.thread_id).collect();
    for row in &mut found {
        row.parent_id = row.parent_id.filter(|parent| ids.contains(parent));
    }
    rows_of(app, found).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topics_match_whole_words() {
        // Postgres reads this pattern, and the parts used here mean the same in Rust.
        let pattern = regex::RegexBuilder::new(&whole_words(&["lab".into(), "c++".into()]))
            .case_insensitive(true)
            .build()
            .unwrap();
        for (text, found) in
            [("Lab today", true), ("the #lab", true), ("label", false), ("I like C++!", true), ("collab", false)]
        {
            assert_eq!(pattern.is_match(text), found, "{text}");
        }
    }
}
