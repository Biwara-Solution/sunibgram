use crate::platform::error::{Error, Result, forbidden, invalid, not_found};
use chrono::{DateTime, Utc};
use sqlx::PgConnection;

pub(super) const ADMIN: &str = "ADMIN";

pub(super) const MEMBER: &str = "MEMBER";

pub(super) fn not_allowed() -> Error {
    forbidden("cannot_manage", "forbidden")
}

pub(super) fn member_not_found() -> Error {
    not_found("member_not_found", "member not found")
}

pub(super) fn already_member() -> Error {
    invalid("already_member", "already a member")
}

#[derive(Clone, Copy)]
pub(super) struct Member {
    pub(super) admin: bool,
    pub(super) admin_since: Option<DateTime<Utc>>,
}

/// An admin manages every member, and those who became an admin later. So a new admin cannot push out the
/// one who started the community.
pub(super) fn can_manage(actor: (i64, Member), target: (i64, Member)) -> bool {
    let ((actor_id, actor), (target_id, target)) = (actor, target);
    actor.admin
        && actor_id != target_id
        && (!target.admin
            || matches!((actor.admin_since, target.admin_since), (Some(mine), Some(theirs)) if mine < theirs))
}

pub(super) async fn find_member(db: &mut PgConnection, community: i64, user: i64) -> Result<Option<Member>> {
    Ok(sqlx::query_as!(
        Member,
        r#"SELECT role = 'ADMIN' AS "admin!", admin_since FROM community_members
        WHERE community_id = $1 AND user_id = $2"#,
        community,
        user
    )
    .fetch_optional(db)
    .await?)
}

pub(super) async fn check_can_manage(change: &mut PgConnection, community: i64, me: i64, user: i64) -> Result<()> {
    let actor = find_member(change, community, me).await?.filter(|actor| actor.admin).ok_or_else(not_allowed)?;
    let target = find_member(change, community, user).await?.ok_or_else(member_not_found)?;
    if can_manage((me, actor), (user, target)) { Ok(()) } else { Err(not_allowed()) }
}

/// Stops the only admin from going. Someone who is deleting their account does not count. The community
/// must be locked, so two admins who go at the same moment are checked one after the other.
pub(super) async fn keep_an_admin(change: &mut PgConnection, community: i64, user: i64) -> Result<()> {
    let admins = sqlx::query_scalar!(
        "SELECT m.user_id FROM community_members m JOIN users u ON u.user_id = m.user_id AND u.delete_after IS NULL
        WHERE m.community_id = $1 AND m.role = 'ADMIN' LIMIT 2",
        community
    )
    .fetch_all(change)
    .await?;
    if admins == [user] {
        return Err(invalid("only_community_admin", "you are the only admin"));
    }
    Ok(())
}

/// The community must be locked. False when the person is in already.
pub(super) async fn add_member(change: &mut PgConnection, community: i64, user: i64) -> Result<bool> {
    let made = sqlx::query!(
        "INSERT INTO community_members (community_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        community,
        user
    )
    .execute(&mut *change)
    .await?;
    if made.rows_affected() == 0 {
        return Ok(false);
    }
    sqlx::query!("DELETE FROM community_requests WHERE community_id = $1 AND user_id = $2", community, user)
        .execute(&mut *change)
        .await?;
    sqlx::query!("UPDATE communities SET member_count = member_count + 1 WHERE community_id = $1", community)
        .execute(change)
        .await?;
    Ok(true)
}

/// The community must be locked. False when the person was not in.
pub(super) async fn remove_member(change: &mut PgConnection, community: i64, user: i64) -> Result<bool> {
    // A public community can be pinned by someone who is not in it.
    sqlx::query!("DELETE FROM user_community_pins WHERE community_id = $1 AND user_id = $2", community, user)
        .execute(&mut *change)
        .await?;
    let gone = sqlx::query!("DELETE FROM community_members WHERE community_id = $1 AND user_id = $2", community, user)
        .execute(&mut *change)
        .await?;
    if gone.rows_affected() == 0 {
        return Ok(false);
    }
    sqlx::query!(
        "UPDATE communities SET member_count = GREATEST(member_count - 1, 0) WHERE community_id = $1",
        community
    )
    .execute(change)
    .await?;
    Ok(true)
}

pub(super) async fn is_banned(change: &mut PgConnection, community: i64, user: i64) -> Result<bool> {
    Ok(sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM community_bans WHERE community_id = $1 AND user_id = $2) AS "banned!""#,
        community,
        user
    )
    .fetch_one(change)
    .await?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeDelta;

    #[test]
    fn who_manages_whom() {
        let early = Member { admin: true, admin_since: Some(Utc::now() - TimeDelta::hours(1)) };
        let late = Member { admin: true, admin_since: Some(Utc::now()) };
        let member = Member { admin: false, admin_since: None };
        for (name, actor, target, want) in [
            ("admin and member", (1, early), (3, member), true),
            ("new admin and member", (2, late), (3, member), true),
            ("admin and someone who became an admin later", (1, early), (2, late), true),
            ("new admin and the first admin", (2, late), (1, early), false),
            ("admin and themselves", (1, early), (1, early), false),
            ("member and member", (3, member), (4, member), false),
        ] {
            assert_eq!(can_manage(actor, target), want, "{name}");
        }
    }
}
