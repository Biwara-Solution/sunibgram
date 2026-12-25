use super::post::forget;
use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::{Json as Body, Me, Query},
    },
};
use axum::{Json, extract::State, http::StatusCode};
use chrono::TimeDelta;
use serde::Deserialize;
use serde_json::{Value, json};

pub const DAY_POST_LASTS: TimeDelta = TimeDelta::hours(24);

#[derive(Deserialize)]
pub(super) struct Days {
    #[serde(default)]
    days: i32,
}

impl Days {
    fn check(&self) -> Result<()> {
        if matches!(self.days, 0 | 30 | 90 | 365) {
            return Ok(());
        }
        Err(invalid("bad_request", "days must be one of: 0, 30, 90, 365"))
    }
}

/// How many posts would leave if posts older than `?days=` were archived now.
pub(super) async fn count_old(State(app): State<App>, me: Me, Query(after): Query<Days>) -> Result<Json<Value>> {
    after.check()?;
    let count = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM threads t WHERE t.user_id = $1 AND t.type = 'POST'
            AND t.archived_at IS NULL AND t.archive_rule IS NULL
            AND t.created_at < now() - make_interval(days => $2) AND NOT is_pinned(t)"#,
        me.id,
        after.days
    )
    .fetch_one(&app.read)
    .await?;
    Ok(Json(json!({ "count": count })))
}

pub(super) async fn archive_after(State(app): State<App>, me: Me, Body(after): Body<Days>) -> Result<StatusCode> {
    after.check()?;
    sqlx::query!("UPDATE user_settings SET archive_after_days = $2 WHERE user_id = $1", me.id, after.days as i16)
        .execute(&app.write)
        .await?;
    if after.days > 0 {
        archive_old(&app, Some(me.id)).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Archives posts by the age their authors chose in Settings: of one person, or of everyone. Pinned posts
/// stay, and so do posts that their author put back.
pub async fn archive_old(app: &App, user: Option<i64>) -> Result<()> {
    let archived = sqlx::query_scalar!(
        "UPDATE threads t SET archived_at = now(), archive_rule = 'age' FROM user_settings s
        WHERE s.archive_after_days > 0 AND ($1::bigint IS NULL OR s.user_id = $1)
            AND t.user_id = s.user_id AND t.type = 'POST' AND t.archived_at IS NULL AND t.archive_rule IS NULL
            AND t.created_at < now() - make_interval(days => s.archive_after_days::integer) AND NOT is_pinned(t)
        RETURNING t.thread_id",
        user
    )
    .fetch_all(&app.write)
    .await?;
    forget(app, &archived).await;
    Ok(())
}
