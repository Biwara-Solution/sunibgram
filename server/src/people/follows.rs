//! Following, and the requests that a private account answers.

use axum::{
    Json, Router,
    extract::State,
    routing::{delete, get, post},
};
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::{Postgres, Transaction};

use super::{FollowView, is_blocked, is_private, tie, views_with_follow};
use crate::{
    activity::{self, Kind},
    app::App,
    core::{
        error::{Result, invalid, not_found},
        http::{Me, Page, Path},
    },
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/users/{id}/follow", post(follow))
        .route("/users/{id}/unfollow", delete(unfollow))
        .route("/follows/me/requests/{id}", post(accept).delete(decline))
        .route("/follows/me/requested", get(requested))
        .route("/follows/{id}/following", get(following))
        .route("/follows/{id}/followers", get(followers))
}

async fn follow(State(app): State<App>, me: Me, Path(other): Path<i64>) -> Result<Json<Value>> {
    if me.id == other {
        return Err(invalid("follow_self", "cannot follow yourself"));
    }
    let tie = tie(&app, me.id, other).await?;
    if tie.blocked {
        return Err(is_blocked());
    }
    if tie.following {
        return Err(invalid("already_following", "already following"));
    }
    if tie.private {
        let asked = sqlx::query!(
            "INSERT INTO follow_requests (target_id, requester_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            other,
            me.id
        )
        .execute(&app.write)
        .await?;
        if asked.rows_affected() > 0 {
            activity::tell(&app, Kind::FollowRequest, me.id, other, [other]);
        }
        return Ok(Json(json!({ "message": "requested successfully", "requested": true })));
    }
    connect(&app, me.id, other, false).await?;
    activity::tell(&app, Kind::Follow, me.id, other, [other]);
    Ok(Json(json!({ "message": "followed successfully", "requested": false })))
}

async fn unfollow(State(app): State<App>, me: Me, Path(other): Path<i64>) -> Result<Json<Value>> {
    if !disconnect(&app, me.id, other).await? {
        return Err(invalid("not_following", "not following"));
    }
    Ok(Json(json!({ "message": "unfollowed successfully" })))
}

async fn connect(app: &App, follower: i64, following: i64, must_have_asked: bool) -> Result<()> {
    let mut change = app.write.begin().await?;
    let asked = take_request(&mut change, follower, following).await?;
    if must_have_asked && !asked {
        return Err(request_not_found());
    }
    let made = sqlx::query!(
        "INSERT INTO follows (follower_id, following_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        follower,
        following
    )
    .execute(&mut *change)
    .await?;
    if made.rows_affected() == 0 {
        return Err(invalid("already_following", "already following"));
    }
    count(&mut change, follower, following, 1).await?;
    change.commit().await?;
    app.cache.forget_tags(&[found_by(follower)]).await;
    Ok(())
}

/// Also takes back a request. False when there was nothing to end.
pub async fn disconnect(app: &App, follower: i64, following: i64) -> Result<bool> {
    let mut change = app.write.begin().await?;
    let ended = sqlx::query!("DELETE FROM follows WHERE follower_id = $1 AND following_id = $2", follower, following)
        .execute(&mut *change)
        .await?;
    let asked = take_request(&mut change, follower, following).await?;
    let followed = ended.rows_affected() > 0;
    if followed {
        count(&mut change, follower, following, -1).await?;
    }
    change.commit().await?;
    app.cache.forget_tags(&[found_by(follower)]).await;
    Ok(followed || asked)
}

/// Every cached search page of one person.
pub fn found_by(viewer: i64) -> String {
    format!("explore:viewer:{viewer}")
}

async fn take_request(change: &mut Transaction<'_, Postgres>, requester: i64, target: i64) -> Result<bool> {
    let taken =
        sqlx::query!("DELETE FROM follow_requests WHERE target_id = $1 AND requester_id = $2", target, requester)
            .execute(&mut **change)
            .await?;
    Ok(taken.rows_affected() > 0)
}

/// Locks both rows in the order of the ids, so two people who follow each other at the same moment never
/// wait for one another.
async fn count(change: &mut Transaction<'_, Postgres>, follower: i64, following: i64, by: i32) -> Result<()> {
    sqlx::query!(
        "WITH two AS (SELECT user_id FROM users WHERE user_id IN ($1, $2) ORDER BY user_id FOR NO KEY UPDATE)
        UPDATE users u SET
            following_count = GREATEST(u.following_count + CASE WHEN u.user_id = $1 THEN $3 ELSE 0 END, 0),
            follower_count = GREATEST(u.follower_count + CASE WHEN u.user_id = $2 THEN $3 ELSE 0 END, 0)
        FROM two WHERE u.user_id = two.user_id",
        follower,
        following,
        by
    )
    .execute(&mut **change)
    .await?;
    Ok(())
}

fn request_not_found() -> crate::core::error::Error {
    not_found("request_not_found", "request not found")
}

async fn accept(State(app): State<App>, me: Me, Path(requester): Path<i64>) -> Result<Json<Value>> {
    accept_request(&app, me.id, requester).await?;
    Ok(Json(json!({ "message": "request accepted successfully" })))
}

pub async fn accept_request(app: &App, me: i64, requester: i64) -> Result<()> {
    connect(app, requester, me, true).await?;
    activity::tell(app, Kind::FollowAccepted, me, requester, [requester]);
    Ok(())
}

async fn decline(State(app): State<App>, me: Me, Path(requester): Path<i64>) -> Result<Json<Value>> {
    let mut change = app.write.begin().await?;
    if !take_request(&mut change, requester, me.id).await? {
        return Err(request_not_found());
    }
    change.commit().await?;
    Ok(Json(json!({ "message": "request declined successfully" })))
}

/// The private accounts that still have to answer, so every Follow button in the app can say so.
async fn requested(State(app): State<App>, me: Me) -> Result<Json<Value>> {
    let ids = sqlx::query_scalar!("SELECT target_id FROM follow_requests WHERE requester_id = $1", me.id)
        .fetch_all(&app.write)
        .await?;
    Ok(Json(json!({ "user_ids": ids })))
}

#[derive(Serialize)]
struct People {
    data: Vec<FollowView>,
    meta: PeopleMeta,
}

#[derive(Serialize)]
struct PeopleMeta {
    total: i64,
    page: i64,
    limit: i64,
}

async fn following(State(app): State<App>, me: Me, Path(user): Path<i64>, page: Page) -> Result<Json<People>> {
    people_around(&app, me.id, user, page, false).await
}

async fn followers(State(app): State<App>, me: Me, Path(user): Path<i64>, page: Page) -> Result<Json<People>> {
    people_around(&app, me.id, user, page, true).await
}

/// The people around a private account are as private as its posts. The total also counts people whom the
/// viewer may not meet, so it is the same number for everyone.
async fn people_around(app: &App, viewer: i64, user: i64, page: Page, followers: bool) -> Result<Json<People>> {
    let tie = tie(app, viewer, user).await?;
    if viewer != user && tie.private && !tie.following {
        return Err(is_private());
    }
    let ids = sqlx::query_scalar!(
        r#"SELECT u.user_id FROM (
            SELECT follower_id AS person, created_at FROM follows WHERE following_id = $2 AND $3
            UNION ALL SELECT following_id, created_at FROM follows WHERE follower_id = $2 AND NOT $3
        ) f JOIN users u ON u.user_id = f.person
        WHERE u.delete_after IS NULL
            AND NOT EXISTS (SELECT 1 FROM user_blocks b WHERE b.blocker_id = $1 AND b.blocked_id = u.user_id)
            AND NOT EXISTS (SELECT 1 FROM user_blocks b WHERE b.blocker_id = u.user_id AND b.blocked_id = $1)
        ORDER BY f.created_at DESC, u.user_id DESC LIMIT $4 OFFSET $5"#,
        viewer,
        user,
        followers,
        page.limit,
        page.offset()
    )
    .fetch_all(&app.read);
    let total = sqlx::query_scalar!(
        r#"SELECT count(*) AS "total!" FROM (
            SELECT follower_id AS person FROM follows WHERE following_id = $1 AND $2
            UNION ALL SELECT following_id FROM follows WHERE follower_id = $1 AND NOT $2
        ) f JOIN users u ON u.user_id = f.person WHERE u.delete_after IS NULL"#,
        user,
        followers
    )
    .fetch_one(&app.read);
    let (ids, total) = tokio::try_join!(ids, total)?;
    let data = views_with_follow(app, viewer, &ids).await?;
    Ok(Json(People { data, meta: PeopleMeta { total, page: page.page, limit: page.limit } }))
}
