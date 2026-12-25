use super::collection::own;
use crate::{
    app::App,
    features::posts::{
        post::{add_to, forget, hold},
        visible::find_visible,
    },
    platform::{
        error::{Result, invalid},
        http::{Json as Body, Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
pub(super) struct Post {
    #[serde(default)]
    thread_id: i64,
}

/// Also saves the post when it was not saved yet.
pub(super) async fn add_post(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Body(sent): Body<Post>,
) -> Result<Json<Value>> {
    if sent.thread_id == 0 {
        return Err(invalid("bad_request", "thread_id is required"));
    }
    own(&app, me.id, id).await?;
    let post = find_visible(&app, me.id, sent.thread_id).await?;
    let mut change = app.write.begin().await?;
    hold(&mut change, post.id).await?;
    let saved = sqlx::query!(
        "INSERT INTO bookmarks (user_id, thread_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        me.id,
        post.id
    )
    .execute(&mut *change)
    .await?;
    sqlx::query!(
        "INSERT INTO bookmark_collection_items (collection_id, user_id, thread_id) VALUES ($1, $2, $3)
        ON CONFLICT DO NOTHING",
        id,
        me.id,
        post.id
    )
    .execute(&mut *change)
    .await?;
    if saved.rows_affected() > 0 {
        add_to(&mut change, "bookmark_count", post.id, 1).await?;
    }
    change.commit().await?;
    if saved.rows_affected() > 0 {
        forget(&app, &[post.id]).await;
    }
    done("thread added to collection successfully")
}

pub(super) async fn remove_post(
    State(app): State<App>,
    me: Me,
    Path((id, post)): Path<(i64, i64)>,
) -> Result<Json<Value>> {
    own(&app, me.id, id).await?;
    sqlx::query!(
        "DELETE FROM bookmark_collection_items WHERE collection_id = $1 AND user_id = $2 AND thread_id = $3",
        id,
        me.id,
        post
    )
    .execute(&app.write)
    .await?;
    done("thread removed from collection successfully")
}
