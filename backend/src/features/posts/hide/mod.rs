use super::visible::find_visible;
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Path},
    },
};
use axum::{extract::State, http::StatusCode};

/// The Not interested button.
pub(super) async fn hide(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<StatusCode> {
    let post = find_visible(&app, me.id, id).await?;
    sqlx::query!("INSERT INTO post_hidden (user_id, thread_id) VALUES ($1, $2) ON CONFLICT DO NOTHING", me.id, post.id)
        .execute(&app.write)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn unhide(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<StatusCode> {
    sqlx::query!(
        "DELETE FROM post_hidden WHERE user_id = $1 AND thread_id IN (
            SELECT CASE WHEN type = 'REPOST' THEN original_thread_id ELSE thread_id END FROM threads
            WHERE thread_id = $2)",
        me.id,
        id
    )
    .execute(&app.write)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
