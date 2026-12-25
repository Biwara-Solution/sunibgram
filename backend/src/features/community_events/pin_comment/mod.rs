use super::comment::{comment_not_found, must_be_admin, row};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Path},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};

pub(super) async fn pin(
    State(app): State<App>,
    me: Me,
    Path((event, comment)): Path<(i64, i64)>,
) -> Result<Json<Value>> {
    must_be_admin(&app, event, me.id, "forbidden: only community admins can pin comments").await?;
    row(&app, event, comment).await?.ok_or_else(comment_not_found)?;
    sqlx::query!("UPDATE community_events SET pinned_comment_id = $2 WHERE id = $1", event, comment)
        .execute(&app.write)
        .await?;
    Ok(Json(json!({ "message": "comment pinned successfully" })))
}

pub(super) async fn unpin(State(app): State<App>, me: Me, Path((event, _)): Path<(i64, i64)>) -> Result<Json<Value>> {
    must_be_admin(&app, event, me.id, "forbidden: only community admins can unpin comments").await?;
    sqlx::query!("UPDATE community_events SET pinned_comment_id = NULL WHERE id = $1", event)
        .execute(&app.write)
        .await?;
    Ok(Json(json!({ "message": "comment unpinned successfully" })))
}
