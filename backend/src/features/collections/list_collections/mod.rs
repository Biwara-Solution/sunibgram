use super::collection::read;
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Query},
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
pub(super) struct About {
    post_id: Option<String>,
}

pub(super) async fn mine(State(app): State<App>, me: Me, Query(about): Query<About>) -> Result<Json<Value>> {
    let post = about.post_id.and_then(|id| id.parse().ok()).unwrap_or(0);
    let collections = read(&app, me.id, post, None).await?;
    let saved = sqlx::query_scalar!(r#"SELECT count(*) AS "saved!" FROM bookmarks WHERE user_id = $1"#, me.id)
        .fetch_one(&app.write)
        .await?;
    Ok(Json(json!({ "data": collections, "saved_count": saved })))
}
