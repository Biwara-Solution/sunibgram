use super::person::user_not_found;
use crate::{
    app::App,
    platform::error::{Error, Result, forbidden},
};
use sqlx::PgExecutor;

pub fn is_private() -> Error {
    forbidden("account_private", "this account is private")
}

pub fn is_blocked() -> Error {
    forbidden("blocked", "blocked")
}

/// What decides whether one person may see or reach another.
#[derive(Clone, Copy)]
pub struct Tie {
    pub private: bool,
    pub following: bool,
    /// One of the two blocked the other.
    pub blocked: bool,
}

/// Reads the tie from `viewer` to `user`. Someone who is leaving is not found.
pub async fn tie(app: &App, viewer: i64, user: i64) -> Result<Tie> {
    tie_in(&app.read, viewer, user).await
}

/// The same inside a change.
pub(super) async fn tie_in(db: impl PgExecutor<'_>, viewer: i64, user: i64) -> Result<Tie> {
    sqlx::query_as!(
        Tie,
        r#"SELECT u.is_private AS private,
            EXISTS (SELECT 1 FROM follows WHERE follower_id = $1 AND following_id = $2) AS "following!",
            EXISTS (SELECT 1 FROM user_blocks WHERE (blocker_id, blocked_id) IN (($1, $2), ($2, $1))) AS "blocked!"
        FROM users u WHERE u.user_id = $2 AND u.delete_after IS NULL"#,
        viewer,
        user
    )
    .fetch_optional(db)
    .await?
    .ok_or_else(user_not_found)
}

/// Refuses when the viewer may not see what this person posts.
pub async fn may_see(app: &App, viewer: i64, user: i64) -> Result<()> {
    if viewer == user {
        return Ok(());
    }
    let tie = tie(app, viewer, user).await?;
    if tie.blocked {
        return Err(is_blocked());
    }
    if tie.private && !tie.following {
        return Err(is_private());
    }
    Ok(())
}

/// Those of `people` who blocked this person or whom this person blocked.
pub async fn blocked_among(app: &App, me: i64, people: &[i64]) -> Result<Vec<i64>> {
    Ok(sqlx::query_scalar!(
        r#"SELECT blocked_id AS "id!" FROM user_blocks WHERE blocker_id = $1 AND blocked_id = ANY($2)
        UNION SELECT blocker_id FROM user_blocks WHERE blocked_id = $1 AND blocker_id = ANY($2)"#,
        me,
        people
    )
    .fetch_all(&app.read)
    .await?)
}

/// SQL that is true while the person in this column has not asked to delete their account. Every list
/// that shows people, or something they made, needs it. Write the column with its table.
pub fn stays(person: &str) -> String {
    format!("NOT EXISTS (SELECT 1 FROM users gone WHERE gone.user_id = {person} AND gone.delete_after IS NOT NULL)")
}

/// SQL that is true when neither blocked the other, the first did not mute the second, and the second is
/// not leaving.
pub fn wants(reader: &str, other: &str) -> String {
    format!(
        "NOT EXISTS (SELECT 1 FROM user_mutes m WHERE m.user_id = {reader} AND m.muted_user_id = {other})
        AND NOT EXISTS (SELECT 1 FROM user_blocks b WHERE b.blocker_id = {reader} AND b.blocked_id = {other})
        AND NOT EXISTS (SELECT 1 FROM user_blocks b WHERE b.blocker_id = {other} AND b.blocked_id = {reader})
        AND {}",
        stays(other)
    )
}
