use crate::{
    app::App,
    features::people::following::found_by,
    platform::error::{Error, Result, forbidden, not_found},
};
use sqlx::PgConnection;

pub(super) const PUBLIC: &str = "PUBLIC";

pub(super) const PRIVATE: &str = "PRIVATE";

pub fn community_not_found() -> Error {
    not_found("community_not_found", "community not found")
}

/// Locks a community until the change ends, so joining, banning and changing roles happen one after the
/// other. Posts can still be written meanwhile. It says whether the community is public.
pub async fn lock(change: &mut PgConnection, community: i64) -> Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT visibility = 'PUBLIC' AS "public!" FROM communities WHERE community_id = $1 FOR NO KEY UPDATE"#,
        community
    )
    .fetch_optional(change)
    .await?
    .ok_or_else(community_not_found)
}

/// Refuses everyone but the admins of the community.
pub async fn require_admin(db: &mut PgConnection, community: i64, user: i64) -> Result<()> {
    let admin = sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM community_members m
            WHERE m.community_id = c.community_id AND m.user_id = $2 AND m.role = 'ADMIN') AS "admin!"
        FROM communities c WHERE c.community_id = $1"#,
        community,
        user
    )
    .fetch_optional(db)
    .await?;
    match admin {
        Some(true) => Ok(()),
        Some(false) => Err(forbidden("community_admins_only", "forbidden")),
        None => Err(community_not_found()),
    }
}

/// Drops the cached search pages of one person, which say where they are a member.
pub(super) async fn changed_for(app: &App, user: i64) {
    app.cache.forget_tags(&[found_by(user)]).await;
}
