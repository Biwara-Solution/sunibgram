use super::list_notices::ITEMS;
use crate::{
    app::App,
    platform::{error::Result, http::Me},
};
use axum::{Json, extract::State};
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;
use std::sync::LazyLock;

const NEW_MOST: i64 = 100;

pub(super) async fn read_at(app: &App, me: i64) -> Result<DateTime<Utc>> {
    Ok(sqlx::query_scalar!("SELECT activity_read_at FROM user_settings WHERE user_id = $1", me)
        .fetch_one(&app.read)
        .await?)
}

pub(super) async fn count_new(State(app): State<App>, me: Me) -> Result<Json<Value>> {
    static COUNT: LazyLock<String> = LazyLock::new(|| {
        format!(
            "SELECT count(*) FROM (SELECT 1 {} AND n.created_at > mine.activity_read_at LIMIT {NEW_MOST}) AS new",
            *ITEMS
        )
    });
    let count: i64 = sqlx::query_scalar(AssertSqlSafe(COUNT.as_str())).bind(me.id).fetch_one(&app.read).await?;
    Ok(Json(json!({ "count": count })))
}

pub(super) async fn mark_read(State(app): State<App>, me: Me) -> Result<Json<Value>> {
    sqlx::query!("UPDATE user_settings SET activity_read_at = now() WHERE user_id = $1", me.id)
        .execute(&app.write)
        .await?;
    Ok(Json(json!({ "message": "activity marked as read" })))
}
