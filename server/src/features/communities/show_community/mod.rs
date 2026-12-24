use super::community::community_not_found;
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Path},
    },
};
use axum::{Json, extract::State};
use serde::Serialize;

#[derive(Serialize)]
struct Rule {
    id: i64,
    text: String,
}

#[derive(Serialize)]
pub(super) struct Community {
    community_id: i64,
    name: String,
    description: String,
    rules: Vec<Rule>,
    category_id: String,
    category_name: String,
    visibility: String,
    banner_url: String,
    member_count: i32,
    /// ADMIN or MEMBER, and empty when the viewer is not a member.
    role: String,
    is_requested: bool,
    is_banned: bool,
}

pub(super) async fn one(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Community>> {
    let found = sqlx::query!(
        r#"SELECT c.name, c.description, c.category_id, cat.name AS "category_name?", c.visibility,
            c.banner_object_name, c.member_count, m.role AS "role?",
            m.user_id IS NULL AND EXISTS (SELECT 1 FROM community_bans b
                WHERE b.community_id = c.community_id AND b.user_id = $2) AS "banned!",
            m.user_id IS NULL AND EXISTS (SELECT 1 FROM community_requests q
                WHERE q.community_id = c.community_id AND q.user_id = $2 AND q.status = 'PENDING') AS "requested!"
        FROM communities c
        LEFT JOIN categories cat ON cat.id = c.category_id
        LEFT JOIN community_members m ON m.community_id = c.community_id AND m.user_id = $2
        WHERE c.community_id = $1"#,
        id,
        me.id
    )
    .fetch_optional(&app.read)
    .await?
    .ok_or_else(community_not_found)?;
    let rules =
        sqlx::query_as!(Rule, "SELECT id, text FROM community_rules WHERE community_id = $1 ORDER BY order_num", id)
            .fetch_all(&app.read)
            .await?;
    Ok(Json(Community {
        community_id: id,
        name: found.name,
        description: found.description,
        rules,
        category_id: found.category_id.map(|id| id.to_string()).unwrap_or_default(),
        category_name: found.category_name.unwrap_or_default(),
        visibility: found.visibility,
        banner_url: app.files.url(&found.banner_object_name),
        member_count: found.member_count,
        role: found.role.unwrap_or_default(),
        is_requested: found.requested && !found.banned,
        is_banned: found.banned,
    }))
}
