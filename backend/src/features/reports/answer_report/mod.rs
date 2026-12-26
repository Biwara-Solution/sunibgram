use super::report::{PENDING, answered, check_status, find, refused};
use crate::{
    app::App,
    features::{
        activity,
        posts::{self, delete_post, post::post_not_found},
    },
    platform::{
        error::Result,
        http::{Json as Body, Me, Path},
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

/// Closes these reports, or opens closed ones again. Returns the ids that changed.
async fn mark(change: &mut PgConnection, ids: &[Uuid], admin: i64, status: &str) -> Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        "UPDATE reports SET status = $2::text,
            closed_by = CASE WHEN $2::text <> 'pending' THEN $3::bigint END,
            closed_at = CASE WHEN $2::text <> 'pending' THEN now() END, updated_at = now()
        WHERE id = ANY($1) AND (status = 'pending') <> ($2::text = 'pending')
        RETURNING id",
        ids,
        status,
        admin
    )
    .fetch_all(change)
    .await
    .map_err(refused)
}

#[derive(Deserialize)]
pub(super) struct Answer {
    #[serde(default)]
    status: String,
}

fn done() -> Json<Value> {
    Json(json!({ "message": "report answered successfully" }))
}

pub(super) async fn set_status(
    State(app): State<App>,
    me: Me,
    Path(id): Path<Uuid>,
    Body(sent): Body<Answer>,
) -> Result<Json<Value>> {
    check_status(&sent.status)?;
    let mut db = app.write.acquire().await?;
    if mark(&mut db, &[id], me.id, &sent.status).await?.is_empty() {
        find(&app, id).await?;
        return Err(answered());
    }
    Ok(done())
}

/// Deletes the post, closes every open report about it and tells the author why.
pub(super) async fn remove_post(State(app): State<App>, me: Me, Path(id): Path<Uuid>) -> Result<Json<Value>> {
    let found = find(&app, id).await?;
    if found.status != PENDING {
        return Err(answered());
    }
    let post = found.reported_post_id.ok_or_else(post_not_found)?;
    let mut change = app.write.begin().await?;
    // The post before its reports, as when the author deletes it at the same moment.
    delete_post::hold(&mut change, post).await?;
    // Read before the delete, because afterwards the reports no longer name the post.
    let about: Vec<Uuid> = sqlx::query_scalar!(
        "SELECT id FROM reports WHERE reported_post_id = $1 AND status = 'pending' ORDER BY id",
        post
    )
    .fetch_all(&mut *change)
    .await?;
    if !mark(&mut change, &about, me.id, "resolved").await?.contains(&id) {
        return Err(answered());
    }
    let notices = activity::save_post_removed(&mut change, id).await?;
    let changed = delete_post::remove_in(&mut change, post).await?;
    change.commit().await?;
    posts::forget(&app, &changed).await;
    notices.announce(&app).await;
    Ok(done())
}
