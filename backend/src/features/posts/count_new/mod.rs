use super::visible;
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
use sqlx::AssertSqlSafe;
use std::{sync::LazyLock, time::Duration};

const NEW_COUNT_LASTS: Duration = Duration::from_secs(15);

const NEW_COUNT_MOST: i64 = 100;

#[derive(Deserialize)]
pub(super) struct Since {
    #[serde(default)]
    since_id: i64,
}

/// How many posts by others came after `since_id`, up to 100.
pub(super) async fn count_new(State(app): State<App>, me: Me, Query(since): Query<Since>) -> Result<Json<Value>> {
    static NEWER: LazyLock<String> = LazyLock::new(|| {
        format!(
            "SELECT count(*) FROM (SELECT 1 FROM threads WHERE threads.thread_id > $2 AND threads.type = 'POST'
                AND threads.user_id <> $1 AND {} LIMIT {NEW_COUNT_MOST}) AS newer",
            *visible::VISIBLE
        )
    });
    let key = format!("feed:new:{}:{}", me.id, since.since_id);
    let count = match app.cache.get::<i64>(&key).await {
        Some(count) => count,
        None => {
            let count = sqlx::query_scalar(AssertSqlSafe(NEWER.as_str()))
                .bind(me.id)
                .bind(since.since_id)
                .fetch_one(&app.read)
                .await?;
            let _ = app.cache.set(&key, &count, NEW_COUNT_LASTS).await;
            count
        }
    };
    Ok(Json(json!({ "count": count })))
}
