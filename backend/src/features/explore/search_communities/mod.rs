use crate::{
    app::App,
    features::people::paging::PageCursor,
    platform::{
        db::{for_viewer, like},
        error::{Result, invalid},
        http::{Me, Query},
    },
};
use axum::{Json, extract::State};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(Deserialize)]
pub(super) struct CommunitySearch {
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
pub(super) async fn communities(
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
