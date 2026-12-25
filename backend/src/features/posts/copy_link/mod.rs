use super::{
    post::{self, forget},
    visible::find_visible,
};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Path},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};

pub(super) async fn copy_link(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let post = find_visible(&app, me.id, id).await?;
    let shares = sqlx::query_scalar!(
        "UPDATE threads SET share_count = share_count + 1 WHERE thread_id = $1 RETURNING share_count",
        post.id
    )
    .fetch_optional(&app.write)
    .await?
    .ok_or_else(post::post_not_found)?;
    forget(&app, &[post.id]).await;
    Ok(Json(json!({ "message": "share recorded successfully", "share_count": shares })))
}
