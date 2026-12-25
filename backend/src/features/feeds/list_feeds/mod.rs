use super::feed::open;
use crate::{
    app::App,
    platform::{error::Result, http::Me},
};
use axum::{Json, extract::State};
use serde_json::{Value, json};
use sqlx::types::Json as Stored;

pub(super) async fn mine(State(app): State<App>, me: Me) -> Result<Json<Value>> {
    let feeds = open(&app, me.id, None).await?;
    let order = sqlx::query_scalar!(
        r#"SELECT feed_order AS "order: Stored<Vec<String>>" FROM user_settings WHERE user_id = $1"#,
        me.id
    )
    .fetch_optional(&app.write)
    .await?;
    Ok(Json(json!({ "data": feeds, "order": order.map(|order| order.0).unwrap_or_default() })))
}
