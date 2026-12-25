use super::{
    community::community_not_found,
    member::{ADMIN, MEMBER, Member, can_manage},
    person::{Listed, Person, person},
};
use crate::{
    app::App,
    features::people::{self, paging::PageCursor},
    platform::{
        db::like,
        error::{Result, forbidden, invalid},
        http::{Me, Path, Query},
    },
};
use axum::{Json, extract::State};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub(super) struct Which {
    #[serde(default)]
    role: String,
    #[serde(default)]
    q: String,
}

#[derive(Serialize)]
pub(super) struct MemberView {
    #[serde(flatten)]
    person: Person,
    role: String,
    is_following: bool,
    /// The viewer may remove this person or change their role.
    can_manage: bool,
}

#[derive(sqlx::FromRow)]
struct FoundMember {
    user_id: i64,
    role: String,
    admin_since: Option<DateTime<Utc>>,
    following: bool,
}

/// Only members see who is in a private community, but its admins are visible to everyone.
pub(super) async fn members(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Query(which): Query<Which>,
    Query(at): Query<PageCursor>,
) -> Result<Json<Listed<MemberView>>> {
    let role = which.role.to_uppercase();
    if !matches!(role.as_str(), "" | ADMIN | MEMBER) {
        return Err(invalid("bad_request", "invalid role"));
    }
    let community = sqlx::query!(
        r#"SELECT c.visibility = 'PUBLIC' AS "public!", m.user_id IS NOT NULL AS "member!",
            COALESCE(m.role = 'ADMIN', false) AS "admin!", m.admin_since AS "admin_since?"
        FROM communities c LEFT JOIN community_members m ON m.community_id = c.community_id AND m.user_id = $2
        WHERE c.community_id = $1"#,
        id,
        me.id
    )
    .fetch_optional(&app.read)
    .await?
    .ok_or_else(community_not_found)?;
    if !community.public && !community.member && role != ADMIN {
        return Err(forbidden("members_only", "forbidden"));
    }
    let viewer = Member { admin: community.admin, admin_since: community.admin_since };
    let words = which.q.trim();
    let pattern = (!words.is_empty()).then(|| like(words));
    // An admin has to be able to remove someone even when one of them blocked the other.
    let found: Vec<FoundMember> = sqlx::query_as(
        "SELECT m.user_id, m.role, m.admin_since,
            EXISTS (SELECT 1 FROM follows f WHERE f.follower_id = $2 AND f.following_id = m.user_id) AS following
        FROM community_members m JOIN users u ON u.user_id = m.user_id AND u.delete_after IS NULL
        WHERE m.community_id = $1 AND ($3 = '' OR m.role = $3)
            AND ($4::text IS NULL OR u.user_name ILIKE $4 OR u.name ILIKE $4)
            AND ($5 OR NOT EXISTS (SELECT 1 FROM user_blocks b
                WHERE (b.blocker_id, b.blocked_id) IN (($2, m.user_id), (m.user_id, $2))))
        ORDER BY m.role, m.joined_at, m.user_id LIMIT $6 OFFSET $7",
    )
    .bind(id)
    .bind(me.id)
    .bind(&role)
    .bind(pattern)
    .bind(viewer.admin)
    .bind(at.limit())
    .bind(at.offset())
    .persistent(false)
    .fetch_all(&app.read)
    .await?;
    let ids: Vec<i64> = found.iter().map(|row| row.user_id).collect();
    let people = people::load(&app, &ids).await?;
    let meta = at.next(found.len());
    let data = found.into_iter().map(|row| {
        let target = Member { admin: row.role == ADMIN, admin_since: row.admin_since };
        MemberView {
            person: person(&app, &people, row.user_id),
            can_manage: can_manage((me.id, viewer), (row.user_id, target)),
            role: row.role,
            is_following: row.following,
        }
    });
    Ok(Json(Listed { data: data.collect(), meta }))
}
