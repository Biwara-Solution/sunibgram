use super::community::require_admin;
use crate::{
    app::App,
    features::posts,
    platform::{
        error::{Result, invalid},
        http::{Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde_json::Value;

/// How many communities a person can keep on top.
pub(super) const PINS_MOST: i64 = 3;

pub(super) async fn pin_post(
    State(app): State<App>,
    me: Me,
    Path((id, thread)): Path<(i64, i64)>,
) -> Result<Json<Value>> {
    require_admin(&mut *app.write.acquire().await?, id, me.id).await?;
    if posts::find(&app, thread).await?.community_id != Some(id) {
        return Err(invalid("not_in_community", "thread does not belong to this community"));
    }
    let pinned = sqlx::query!(
        "UPDATE communities SET pinned_thread_id = $2
        WHERE community_id = $1 AND pinned_thread_id IS DISTINCT FROM $2",
        id,
        thread
    )
    .execute(&app.write)
    .await?;
    if pinned.rows_affected() == 0 {
        return Err(invalid("already_pinned", "already pinned"));
    }
    done("thread pinned successfully")
}

pub(super) async fn unpin_post(
    State(app): State<App>,
    me: Me,
    Path((id, thread)): Path<(i64, i64)>,
) -> Result<Json<Value>> {
    require_admin(&mut *app.write.acquire().await?, id, me.id).await?;
    let ended = sqlx::query!(
        "UPDATE communities SET pinned_thread_id = NULL WHERE community_id = $1 AND pinned_thread_id = $2",
        id,
        thread
    )
    .execute(&app.write)
    .await?;
    if ended.rows_affected() == 0 {
        return Err(invalid("not_pinned", "not pinned"));
    }
    done("thread unpinned successfully")
}
