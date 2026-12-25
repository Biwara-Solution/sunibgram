use super::{
    answer_request::request_not_found,
    community::{changed_for, community_not_found, lock},
    member::{already_member, find_member, is_banned},
};
use crate::{
    app::App,
    features::{
        activity::{self, kind::Kind},
        people,
        posts::create_post::banned,
    },
    platform::{
        error::{Result, invalid},
        http::{Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde_json::Value;

pub(super) async fn ask(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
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

pub(super) async fn cancel(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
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
