use super::{
    archive_old::DAY_POST_LASTS,
    post::{POST, find_own, forget},
};
use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::{Me, Path},
    },
};
use axum::{extract::State, http::StatusCode};
use chrono::Utc;

pub(super) async fn archive(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<StatusCode> {
    let own = find_own(&app, me.id, id).await?;
    if own.kind != POST {
        return Err(invalid("not_a_post", "only your own posts can be archived"));
    }
    if !own.is_archived() {
        sqlx::query!(
            "UPDATE threads SET archived_at = now(),
                archive_rule = CASE WHEN archive_rule = 'day' THEN 'day' ELSE 'author' END WHERE thread_id = $1",
            id
        )
        .execute(&app.write)
        .await?;
        forget(&app, &[id]).await;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Gives a 24-hour post only the rest of its day.
pub(super) async fn restore(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<StatusCode> {
    let own = find_own(&app, me.id, id).await?;
    if !own.is_archived() {
        return Ok(StatusCode::NO_CONTENT);
    }
    if own.is_day_post() && Utc::now() - own.created_at >= DAY_POST_LASTS {
        return Err(invalid("day_post_ended", "a 24-hour post cannot come back"));
    }
    sqlx::query!(
        "UPDATE threads SET archived_at = CASE WHEN archive_rule = 'day' THEN created_at + interval '24 hours' END,
            archive_rule = CASE WHEN archive_rule = 'day' THEN 'day' ELSE 'never' END WHERE thread_id = $1",
        id
    )
    .execute(&app.write)
    .await?;
    forget(&app, &[id]).await;
    Ok(StatusCode::NO_CONTENT)
}
