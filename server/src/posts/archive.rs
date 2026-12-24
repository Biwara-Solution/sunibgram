//! The archive: posts that only their author still finds.

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post, put},
};
use chrono::{TimeDelta, Utc};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{
    POST, forget,
    list::{Filter, answer},
    view::Answer,
    write::find_own,
};
use crate::{
    app::App,
    core::{
        error::{Result, invalid},
        http::{Cursor, Json as Body, Me, Path, Query},
    },
};

pub const DAY_POST_LASTS: TimeDelta = TimeDelta::hours(24);

pub fn routes() -> Router<App> {
    Router::new()
        .route("/threads/archive", get(read))
        .route("/threads/archive/old", get(count_old))
        .route("/threads/archive/after", put(archive_after))
        .route("/threads/{id}/archive", post(archive).delete(restore))
}

#[derive(Deserialize)]
struct Words {
    #[serde(default)]
    q: String,
}

async fn read(
    State(app): State<App>,
    me: Me,
    Query(words): Query<Words>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer>> {
    let filter = Filter { archived: true, words: words.q.trim().to_owned(), ..Filter::default() };
    answer(&app, me.id, filter, &at).await
}

async fn archive(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<StatusCode> {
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
async fn restore(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<StatusCode> {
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

#[derive(Deserialize)]
struct Days {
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
async fn count_old(State(app): State<App>, me: Me, Query(after): Query<Days>) -> Result<Json<Value>> {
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

async fn archive_after(State(app): State<App>, me: Me, Body(after): Body<Days>) -> Result<StatusCode> {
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
