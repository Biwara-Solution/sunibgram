use super::post::{self, add_to, find, find_own, forget, post_not_found};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Path},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};
use sqlx::PgConnection;

pub(super) async fn delete(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    find_own(&app, me.id, id).await?;
    remove(&app, id).await?;
    Ok(Json(json!({ "message": "thread deleted successfully" })))
}

/// Deletes a post, its reposts and, through the links of the tables, its likes, saves, files and poll.
/// Replies stay.
pub async fn remove(app: &App, id: i64) -> Result<()> {
    let mut change = app.write.begin().await?;
    let changed = remove_in(&mut change, id).await?;
    change.commit().await?;
    forget(app, &changed).await;
    Ok(())
}

/// Locks a post that will be deleted. Reposting locks the original before its repost, so this does too.
pub async fn hold(change: &mut PgConnection, id: i64) -> Result<()> {
    sqlx::query!(
        "SELECT thread_id FROM threads WHERE thread_id =
            (SELECT original_thread_id FROM threads WHERE thread_id = $1 AND type = 'REPOST')
        FOR NO KEY UPDATE",
        id
    )
    .fetch_optional(&mut *change)
    .await?;
    sqlx::query!("SELECT thread_id FROM threads WHERE thread_id = $1 FOR UPDATE", id)
        .fetch_optional(&mut *change)
        .await?;
    Ok(())
}

/// The same as [`remove`] inside a larger change. Returns the posts to [`forget`] after it is saved.
pub async fn remove_in(change: &mut PgConnection, id: i64) -> Result<Vec<i64>> {
    hold(change, id).await?;
    let gone =
        sqlx::query!("DELETE FROM threads WHERE thread_id = $1 RETURNING type, parent_id, original_thread_id", id)
            .fetch_optional(&mut *change)
            .await?;
    let Some(gone) = gone else { return Ok(Vec::new()) };
    let counted = if gone.r#type == post::REPOST {
        gone.original_thread_id.map(|original| ("repost_count", original))
    } else {
        sqlx::query!("DELETE FROM threads WHERE type = 'REPOST' AND original_thread_id = $1", id)
            .execute(&mut *change)
            .await?;
        gone.parent_id.map(|parent| ("comment_count", parent))
    };
    let mut changed = vec![id];
    if let Some((column, other)) = counted {
        add_to(change, column, other, -1).await?;
        changed.push(other);
    }
    Ok(changed)
}

/// Takes a post out of a community and leaves it on the profile of its author. A post from a private
/// community would then be public, and a reply has no place of its own, so these are deleted. The caller
/// checks that an admin of the community asks.
pub async fn remove_from_community(app: &App, community: i64, id: i64) -> Result<()> {
    let post = find(app, id).await?;
    if post.community_id != Some(community) {
        return Err(post_not_found());
    }
    let public = sqlx::query_scalar!(
        r#"SELECT visibility = 'PUBLIC' AS "public!" FROM communities WHERE community_id = $1"#,
        community
    )
    .fetch_one(&app.write)
    .await?;
    if !public || post.parent_id.is_some() {
        return remove(app, id).await;
    }
    let mut change = app.write.begin().await?;
    let changed = sqlx::query_scalar!(
        "WITH talk AS (SELECT thread_id FROM threads WHERE thread_id = $1 OR root_id = $1)
        UPDATE threads SET community_id = NULL WHERE thread_id IN (
            SELECT thread_id FROM talk
            UNION ALL
            SELECT t.thread_id FROM threads t JOIN talk ON t.original_thread_id = talk.thread_id AND t.type = 'REPOST'
        ) RETURNING thread_id",
        id
    )
    .fetch_all(&mut *change)
    .await?;
    sqlx::query!("UPDATE communities SET pinned_thread_id = NULL WHERE pinned_thread_id = $1", id)
        .execute(&mut *change)
        .await?;
    change.commit().await?;
    forget(app, &changed).await;
    Ok(())
}
