//! Who is in a community: joining, leaving, roles, bans and the requests to join a private one.

use std::collections::HashMap;

use axum::{
    Json, Router,
    extract::State,
    routing::{delete, get, patch, post, put},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;

use super::{changed_for, community_not_found, lock, require_admin};
use crate::{
    activity::{self, Kind},
    app::App,
    core::{
        db::like,
        error::{Error, Result, forbidden, invalid, not_found},
        http::{Json as Body, Me, Path, Query},
        text,
    },
    people::{
        self,
        blocks::{NextPage, PageCursor},
    },
    posts::write::banned,
};

const ADMIN: &str = "ADMIN";
const MEMBER: &str = "MEMBER";
const REASON_MOST: usize = 200;

pub fn routes() -> Router<App> {
    Router::new()
        .route("/communities/{id}/join", post(join))
        .route("/communities/{id}/leave", delete(leave))
        .route("/communities/{id}/members", get(members))
        .route("/communities/{id}/members/{user}", delete(remove))
        .route("/communities/{id}/members/{user}/role", patch(set_role))
        .route("/communities/{id}/bans", get(bans))
        .route("/communities/{id}/bans/{user}", put(ban).delete(lift_ban))
        .route("/communities/{id}/requests", post(ask).delete(cancel).get(requests))
        .route("/communities/{id}/requests/{user}/approve", post(approve))
        .route("/communities/{id}/requests/{user}/decline", post(decline))
}

fn done(message: &str) -> Result<Json<Value>> {
    Ok(Json(json!({ "message": message })))
}

fn not_allowed() -> Error {
    forbidden("cannot_manage", "forbidden")
}

fn member_not_found() -> Error {
    not_found("member_not_found", "member not found")
}

fn already_member() -> Error {
    invalid("already_member", "already a member")
}

fn request_not_found() -> Error {
    not_found("request_not_found", "request not found")
}

#[derive(Clone, Copy)]
struct Member {
    admin: bool,
    admin_since: Option<DateTime<Utc>>,
}

/// An admin manages every member, and those who became an admin later. So a new admin cannot push out the
/// one who started the community.
fn can_manage(actor: (i64, Member), target: (i64, Member)) -> bool {
    let ((actor_id, actor), (target_id, target)) = (actor, target);
    actor.admin
        && actor_id != target_id
        && (!target.admin
            || matches!((actor.admin_since, target.admin_since), (Some(mine), Some(theirs)) if mine < theirs))
}

async fn find_member(db: &mut PgConnection, community: i64, user: i64) -> Result<Option<Member>> {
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

async fn check_can_manage(change: &mut PgConnection, community: i64, me: i64, user: i64) -> Result<()> {
    let actor = find_member(change, community, me).await?.filter(|actor| actor.admin).ok_or_else(not_allowed)?;
    let target = find_member(change, community, user).await?.ok_or_else(member_not_found)?;
    if can_manage((me, actor), (user, target)) { Ok(()) } else { Err(not_allowed()) }
}

/// Stops the only admin from going. Someone who is deleting their account does not count. The community
/// must be locked, so two admins who go at the same moment are checked one after the other.
async fn keep_an_admin(change: &mut PgConnection, community: i64, user: i64) -> Result<()> {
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
async fn add_member(change: &mut PgConnection, community: i64, user: i64) -> Result<bool> {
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
async fn remove_member(change: &mut PgConnection, community: i64, user: i64) -> Result<bool> {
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

async fn is_banned(change: &mut PgConnection, community: i64, user: i64) -> Result<bool> {
    Ok(sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM community_bans WHERE community_id = $1 AND user_id = $2) AS "banned!""#,
        community,
        user
    )
    .fetch_one(change)
    .await?)
}

// Members ---------------------------------------------------------------------------------------

async fn join(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let mut change = app.write.begin().await?;
    let public = lock(&mut change, id).await?;
    if find_member(&mut change, id, me.id).await?.is_some() {
        return Err(already_member());
    }
    if !public {
        return Err(invalid("community_private", "community is private, send a join request instead"));
    }
    if is_banned(&mut change, id, me.id).await? {
        return Err(banned());
    }
    add_member(&mut change, id, me.id).await?;
    change.commit().await?;
    changed_for(&app, me.id).await;
    done("joined community successfully")
}

async fn leave(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let mut change = app.write.begin().await?;
    lock(&mut change, id).await?;
    keep_an_admin(&mut change, id, me.id).await?;
    if !remove_member(&mut change, id, me.id).await? {
        return Err(member_not_found());
    }
    change.commit().await?;
    changed_for(&app, me.id).await;
    done("left community successfully")
}

async fn remove(State(app): State<App>, me: Me, Path((id, user)): Path<(i64, i64)>) -> Result<Json<Value>> {
    let mut change = app.write.begin().await?;
    lock(&mut change, id).await?;
    check_can_manage(&mut change, id, me.id, user).await?;
    remove_member(&mut change, id, user).await?;
    change.commit().await?;
    changed_for(&app, user).await;
    done("member removed successfully")
}

#[derive(Deserialize)]
struct NewRole {
    #[serde(default)]
    role: String,
}

async fn set_role(
    State(app): State<App>,
    me: Me,
    Path((id, user)): Path<(i64, i64)>,
    Body(wish): Body<NewRole>,
) -> Result<Json<Value>> {
    match wish.role.as_str() {
        ADMIN | MEMBER => {}
        "" => return Err(invalid("bad_request", "role is required")),
        _ => return Err(invalid("bad_request", "invalid role")),
    }
    let mut change = app.write.begin().await?;
    lock(&mut change, id).await?;
    if user == me.id {
        // Everyone may step down. Nobody makes themselves an admin.
        if !find_member(&mut change, id, me.id).await?.is_some_and(|member| member.admin) {
            return Err(not_allowed());
        }
    } else {
        check_can_manage(&mut change, id, me.id, user).await?;
    }
    if wish.role == MEMBER {
        keep_an_admin(&mut change, id, user).await?;
    }
    sqlx::query!(
        "UPDATE community_members SET role = $3::varchar,
            admin_since = CASE WHEN $3::varchar = 'ADMIN' THEN COALESCE(admin_since, now()) END
        WHERE community_id = $1 AND user_id = $2",
        id,
        user,
        wish.role
    )
    .execute(&mut *change)
    .await?;
    change.commit().await?;
    done("role updated successfully")
}

#[derive(Deserialize)]
struct Which {
    #[serde(default)]
    role: String,
    #[serde(default)]
    q: String,
}

#[derive(Serialize)]
struct Person {
    user_id: i64,
    username: String,
    name: String,
    avatar_url: String,
    faculty: String,
}

fn person(app: &App, people: &HashMap<i64, people::Person>, id: i64) -> Person {
    let view = people.get(&id).map(|person| person.view(app)).unwrap_or_default();
    Person {
        user_id: id,
        username: view.username,
        name: view.name,
        avatar_url: view.avatar_url,
        faculty: view.faculty_name,
    }
}

#[derive(Serialize)]
struct Listed<T> {
    data: Vec<T>,
    meta: NextPage,
}

#[derive(Serialize)]
struct MemberView {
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
async fn members(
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

// Bans ------------------------------------------------------------------------------------------

#[derive(Serialize)]
struct Banned {
    #[serde(flatten)]
    person: Person,
    reason: String,
    created_at: String,
    /// 0 when that admin deleted their account.
    banned_by: i64,
    banned_name: String,
}

async fn bans(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Query(at): Query<PageCursor>,
) -> Result<Json<Listed<Banned>>> {
    require_admin(&mut *app.write.acquire().await?, id, me.id).await?;
    let found = sqlx::query!(
        "SELECT b.user_id, b.reason, b.created_at, b.banned_by
        FROM community_bans b JOIN users u ON u.user_id = b.user_id AND u.delete_after IS NULL
        WHERE b.community_id = $1 ORDER BY b.created_at DESC, b.user_id LIMIT $2 OFFSET $3",
        id,
        at.limit(),
        at.offset()
    )
    .fetch_all(&app.read)
    .await?;
    let ids: Vec<i64> = found.iter().flat_map(|row| [Some(row.user_id), row.banned_by]).flatten().collect();
    let people = people::load(&app, &ids).await?;
    let meta = at.next(found.len());
    let data = found.into_iter().map(|row| Banned {
        person: person(&app, &people, row.user_id),
        reason: row.reason,
        created_at: text::time(row.created_at),
        banned_by: row.banned_by.unwrap_or(0),
        banned_name: row.banned_by.and_then(|by| people.get(&by)).map(|by| by.username.clone()).unwrap_or_default(),
    });
    Ok(Json(Listed { data: data.collect(), meta }))
}

#[derive(Deserialize)]
struct Why {
    #[serde(default)]
    reason: String,
}

async fn ban(
    State(app): State<App>,
    me: Me,
    Path((id, user)): Path<(i64, i64)>,
    Body(why): Body<Why>,
) -> Result<Json<Value>> {
    let reason = why.reason.trim();
    let mut change = app.write.begin().await?;
    lock(&mut change, id).await?;
    require_admin(&mut change, id, me.id).await?;
    if text::length(reason) > REASON_MOST {
        return Err(invalid("reason_too_long", "reason is too long"));
    }
    if find_member(&mut change, id, user).await?.is_some_and(|member| member.admin) {
        return Err(invalid("remove_admin_first", "take the admin role first"));
    }
    let there = sqlx::query_scalar!(r#"SELECT EXISTS (SELECT 1 FROM users WHERE user_id = $1) AS "there!""#, user)
        .fetch_one(&mut *change)
        .await?;
    if !there {
        return Err(people::user_not_found());
    }
    remove_member(&mut change, id, user).await?;
    sqlx::query!("DELETE FROM community_requests WHERE community_id = $1 AND user_id = $2", id, user)
        .execute(&mut *change)
        .await?;
    sqlx::query!(
        "DELETE FROM community_event_invitees i USING community_events e
        WHERE e.id = i.community_event_id AND e.community_id = $1 AND i.user_id = $2",
        id,
        user
    )
    .execute(&mut *change)
    .await?;
    // When two admins ban one after the other, the first ban stays.
    sqlx::query!(
        "INSERT INTO community_bans (community_id, user_id, banned_by, reason) VALUES ($1, $2, $3, $4)
        ON CONFLICT DO NOTHING",
        id,
        user,
        me.id,
        reason
    )
    .execute(&mut *change)
    .await?;
    change.commit().await?;
    changed_for(&app, user).await;
    done("person banned successfully")
}

async fn lift_ban(State(app): State<App>, me: Me, Path((id, user)): Path<(i64, i64)>) -> Result<Json<Value>> {
    require_admin(&mut *app.write.acquire().await?, id, me.id).await?;
    let lifted = sqlx::query!("DELETE FROM community_bans WHERE community_id = $1 AND user_id = $2", id, user)
        .execute(&app.write)
        .await?;
    if lifted.rows_affected() == 0 {
        return Err(not_found("ban_not_found", "ban not found"));
    }
    changed_for(&app, user).await;
    done("ban lifted successfully")
}

// Requests --------------------------------------------------------------------------------------

async fn ask(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let creator = sqlx::query_scalar!("SELECT user_id FROM communities WHERE community_id = $1", id)
        .fetch_optional(&app.read)
        .await?
        .ok_or_else(community_not_found)?;
    // Someone who blocked the person who made the community, or was blocked by them, stays out.
    if !people::blocked_among(&app, me.id, &[creator]).await?.is_empty() {
        return Err(people::is_blocked());
    }
    let mut change = app.write.begin().await?;
    if lock(&mut change, id).await? {
        return Err(invalid("community_public", "community is not private, use join instead"));
    }
    if find_member(&mut change, id, me.id).await?.is_some() {
        return Err(already_member());
    }
    if is_banned(&mut change, id, me.id).await? {
        return Err(banned());
    }
    let asked = sqlx::query!(
        "INSERT INTO community_requests AS r (community_id, user_id) VALUES ($1, $2)
        ON CONFLICT (community_id, user_id) DO UPDATE
            SET status = 'PENDING', created_at = now(), updated_at = now() WHERE r.status <> 'PENDING'",
        id,
        me.id
    )
    .execute(&mut *change)
    .await?;
    if asked.rows_affected() == 0 {
        return Err(invalid("request_pending", "request already pending"));
    }
    let admins =
        sqlx::query_scalar!("SELECT user_id FROM community_members WHERE community_id = $1 AND role = 'ADMIN'", id)
            .fetch_all(&mut *change)
            .await?;
    change.commit().await?;
    changed_for(&app, me.id).await;
    activity::tell(&app, Kind::CommunityRequest, me.id, id, admins);
    done("join request sent")
}

async fn cancel(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let gone = sqlx::query!(
        "DELETE FROM community_requests WHERE community_id = $1 AND user_id = $2 AND status = 'PENDING'",
        id,
        me.id
    )
    .execute(&app.write)
    .await?;
    if gone.rows_affected() == 0 {
        return Err(request_not_found());
    }
    changed_for(&app, me.id).await;
    done("join request cancelled")
}

async fn approve(State(app): State<App>, me: Me, Path((id, user)): Path<(i64, i64)>) -> Result<Json<Value>> {
    let mut change = app.write.begin().await?;
    lock(&mut change, id).await?;
    require_admin(&mut change, id, me.id).await?;
    let taken = sqlx::query!(
        "DELETE FROM community_requests WHERE community_id = $1 AND user_id = $2 AND status = 'PENDING'",
        id,
        user
    )
    .execute(&mut *change)
    .await?;
    if taken.rows_affected() == 0 {
        return Err(request_not_found());
    }
    if is_banned(&mut change, id, user).await? {
        return Err(banned());
    }
    if !add_member(&mut change, id, user).await? {
        return Err(already_member());
    }
    change.commit().await?;
    changed_for(&app, user).await;
    activity::tell(&app, Kind::CommunityAccepted, me.id, id, [user]);
    done("request approved")
}

async fn decline(State(app): State<App>, me: Me, Path((id, user)): Path<(i64, i64)>) -> Result<Json<Value>> {
    require_admin(&mut *app.write.acquire().await?, id, me.id).await?;
    let declined = sqlx::query!(
        "UPDATE community_requests SET status = 'DECLINED', updated_at = now()
        WHERE community_id = $1 AND user_id = $2 AND status = 'PENDING'",
        id,
        user
    )
    .execute(&app.write)
    .await?;
    if declined.rows_affected() == 0 {
        return Err(request_not_found());
    }
    changed_for(&app, user).await;
    done("request declined")
}

#[derive(Serialize)]
struct Asking {
    #[serde(flatten)]
    person: Person,
    created_at: String,
}

#[derive(Serialize)]
struct Requests {
    data: Vec<Asking>,
}

// shortcut: an admin sees the newest 100 requests, and the next ones after answering these. Page the list
// when communities get more than that at once.
async fn requests(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Requests>> {
    require_admin(&mut *app.write.acquire().await?, id, me.id).await?;
    let found = sqlx::query!(
        "SELECT q.user_id, q.created_at
        FROM community_requests q JOIN users u ON u.user_id = q.user_id AND u.delete_after IS NULL
        WHERE q.community_id = $1 AND q.status = 'PENDING' ORDER BY q.created_at DESC, q.user_id LIMIT 100",
        id
    )
    .fetch_all(&app.read)
    .await?;
    let ids: Vec<i64> = found.iter().map(|row| row.user_id).collect();
    let people = people::load(&app, &ids).await?;
    let data = found
        .into_iter()
        .map(|row| Asking { person: person(&app, &people, row.user_id), created_at: text::time(row.created_at) });
    Ok(Json(Requests { data: data.collect() }))
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;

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
