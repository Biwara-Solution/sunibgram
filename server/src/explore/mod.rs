//! Search and suggestions: posts, people, communities and topics.

use axum::{Json, Router, extract::State, routing::get};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    app::App,
    core::{
        db::{for_viewer, like},
        error::{Error, Result, invalid},
        http::{Cursor, Me, Query},
    },
    people::blocks::PageCursor,
    posts::{list, view},
};

mod people;
mod topics;

pub fn routes() -> Router<App> {
    Router::new()
        .route("/explore/top", get(top))
        .route("/explore/latest", get(latest))
        .route("/explore/communities", get(communities))
        .merge(people::routes())
        .merge(topics::routes())
}

/// SQL that is true when neither the viewer `$1` nor the person in this column blocked the other.
pub(crate) fn unblocked(person: &str) -> String {
    format!(
        "NOT EXISTS (SELECT 1 FROM user_blocks b WHERE b.blocker_id = $1 AND b.blocked_id = {person})
        AND NOT EXISTS (SELECT 1 FROM user_blocks b WHERE b.blocker_id = {person} AND b.blocked_id = $1)"
    )
}

fn query_required() -> Error {
    invalid("query_required", "query is required")
}

// Posts -----------------------------------------------------------------------------------------

#[derive(Deserialize)]
struct PostSearch {
    #[serde(default)]
    q: String,
    faculty: Option<String>,
    days: Option<String>,
    #[serde(default)]
    from: String,
}

async fn top(
    State(app): State<App>,
    me: Me,
    Query(asked): Query<PostSearch>,
    Query(at): Query<Cursor>,
) -> Result<Json<view::Answer>> {
    posts(&app, me.id, list::Sort::Top, asked, &at).await
}

async fn latest(
    State(app): State<App>,
    me: Me,
    Query(asked): Query<PostSearch>,
    Query(at): Query<Cursor>,
) -> Result<Json<view::Answer>> {
    posts(&app, me.id, list::Sort::Recent, asked, &at).await
}

async fn posts(app: &App, me: i64, sort: list::Sort, asked: PostSearch, at: &Cursor) -> Result<Json<view::Answer>> {
    let words = asked.q.trim();
    if words.is_empty() {
        return Err(query_required());
    }
    let from = asked.from.trim().trim_start_matches('@');
    let filter = list::Filter {
        sort,
        words: words.to_owned(),
        faculty: asked.faculty.and_then(|id| id.parse().ok()).filter(|id| *id > 0),
        days: asked.days.and_then(|days| days.parse().ok()).filter(|days| *days > 0),
        username: (!from.is_empty()).then(|| from.to_owned()),
        ..list::Filter::default()
    };
    list::answer(app, me, filter, at).await
}

// Communities -----------------------------------------------------------------------------------

#[derive(Deserialize)]
struct CommunitySearch {
    #[serde(default)]
    q: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    membership: String,
}

#[derive(sqlx::FromRow, Serialize)]
struct Community {
    community_id: i64,
    community_name: String,
    description: String,
    category: String,
    is_private: bool,
    is_join: bool,
    is_pinned: bool,
    is_requested: bool,
    /// The name of the file until the answer is made.
    banner_url: String,
}

/// Private communities too: students can ask to join them. A search puts names that start with the words
/// first. Your own communities start with the pinned ones, then the ones you joined last. The rest is
/// sorted by size. Communities that banned you are left out.
async fn communities(
    State(app): State<App>,
    me: Me,
    Query(asked): Query<CommunitySearch>,
    Query(at): Query<PageCursor>,
) -> Result<Json<Value>> {
    let category = match asked.category.as_str() {
        "" => None,
        id => Some(id.parse::<Uuid>().map_err(|_| invalid("invalid_category", "invalid category id"))?),
    };
    let mut query = for_viewer(
        me.id,
        "SELECT c.community_id, c.name AS community_name, c.description, COALESCE(cat.name, '') AS category,
            c.visibility = 'PRIVATE' AS is_private, m.user_id IS NOT NULL AS is_join,
            EXISTS (SELECT 1 FROM user_community_pins p
                WHERE p.community_id = c.community_id AND p.user_id = $1) AS is_pinned,
            EXISTS (SELECT 1 FROM community_requests q
                WHERE q.community_id = c.community_id AND q.user_id = $1 AND q.status = 'PENDING') AS is_requested,
            c.banner_object_name AS banner_url
        FROM communities c LEFT JOIN categories cat ON cat.id = c.category_id
        LEFT JOIN community_members m ON m.community_id = c.community_id AND m.user_id = $1
        WHERE NOT EXISTS (SELECT 1 FROM community_bans ban
            WHERE ban.community_id = c.community_id AND ban.user_id = $1)",
    );
    let words = asked.q.trim();
    if !words.is_empty() {
        let any = like(words);
        query.push(" AND (c.name ILIKE ").push_bind(any.clone());
        query.push(" OR c.description ILIKE ").push_bind(any.clone());
        query.push(" OR cat.name ILIKE ").push_bind(any).push(")");
    }
    if let Some(category) = category {
        query.push(" AND c.category_id = ").push_bind(category);
    }
    match asked.membership.as_str() {
        "joined" => {
            query.push(" AND m.user_id IS NOT NULL");
        }
        "not_joined" => {
            query.push(" AND m.user_id IS NULL");
        }
        _ => {}
    }
    query.push(" ORDER BY ");
    if !words.is_empty() {
        // Without the first %, the pattern of `like` means "starts with".
        query.push("c.name ILIKE ").push_bind(like(words).split_off(1)).push(" DESC, ");
    }
    if asked.membership == "joined" {
        query.push("is_pinned DESC, m.joined_at DESC, ");
    }
    query.push("c.member_count DESC, c.community_id LIMIT ");
    query.push_bind(at.limit()).push(" OFFSET ").push_bind(at.offset());
    let mut found: Vec<Community> = query.build_query_as().persistent(words.is_empty()).fetch_all(&app.read).await?;
    for community in &mut found {
        community.banner_url = app.files.url(&community.banner_url);
    }
    Ok(Json(json!({ "meta": at.next(found.len()), "data": found })))
}
