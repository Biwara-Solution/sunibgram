//! Blocking and muting.

use axum::{
    Json, Router,
    extract::State,
    routing::{delete, get, post},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{PersonView, follows, stays, user_not_found, views};
use crate::{
    app::App,
    core::{
        error::{Result, invalid},
        http::{Me, Path, Query},
    },
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/users/me/blocks", get(blocked))
        .route("/users/{id}/block", post(block))
        .route("/users/{id}/unblock", delete(unblock))
        .route("/users/me/mutes", get(muted))
        .route("/users/{id}/mute", post(mute))
        .route("/users/{id}/unmute", delete(unmute))
}

async fn exists(app: &App, user: i64) -> Result<()> {
    let there = sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM users WHERE user_id = $1 AND delete_after IS NULL) AS "there!""#,
        user
    )
    .fetch_one(&app.read)
    .await?;
    if there { Ok(()) } else { Err(user_not_found()) }
}

async fn block(State(app): State<App>, me: Me, Path(other): Path<i64>) -> Result<Json<Value>> {
    if me.id == other {
        return Err(invalid("block_self", "cannot block yourself"));
    }
    exists(&app, other).await?;
    let made = sqlx::query!(
        "INSERT INTO user_blocks (blocker_id, blocked_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        me.id,
        other
    )
    .execute(&app.write)
    .await?;
    if made.rows_affected() == 0 {
        return Err(invalid("already_blocked", "already blocked"));
    }
    follows::disconnect(&app, me.id, other).await?;
    follows::disconnect(&app, other, me.id).await?;
    changed(&app, me.id, other).await?;
    Ok(Json(json!({ "message": "blocked successfully" })))
}

async fn unblock(State(app): State<App>, me: Me, Path(other): Path<i64>) -> Result<Json<Value>> {
    let ended = sqlx::query!("DELETE FROM user_blocks WHERE blocker_id = $1 AND blocked_id = $2", me.id, other)
        .execute(&app.write)
        .await?;
    if ended.rows_affected() == 0 {
        return Err(invalid("not_blocked", "not blocked"));
    }
    changed(&app, me.id, other).await?;
    Ok(Json(json!({ "message": "unblocked successfully" })))
}

/// An open conversation of the two shows at once whether they can write.
async fn changed(app: &App, one: i64, other: i64) -> Result<()> {
    app.cache.forget_tags(&[follows::found_by(one), follows::found_by(other)]).await;
    let pair = format!("{}:{}", one.min(other), one.max(other));
    let room = sqlx::query_scalar!("SELECT room_id FROM chat_rooms WHERE pair_key = $1", pair)
        .fetch_optional(&app.read)
        .await?;
    if let Some(room) = room {
        app.live.send(&[one, other], "room:changed", json!({ "room_id": room })).await;
    }
    Ok(())
}

async fn mute(State(app): State<App>, me: Me, Path(other): Path<i64>) -> Result<Json<Value>> {
    if me.id == other {
        return Err(invalid("mute_self", "cannot mute yourself"));
    }
    exists(&app, other).await?;
    let made = sqlx::query!(
        "INSERT INTO user_mutes (user_id, muted_user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        me.id,
        other
    )
    .execute(&app.write)
    .await?;
    if made.rows_affected() == 0 {
        return Err(invalid("already_muted", "already muted"));
    }
    app.cache.forget_tags(&[follows::found_by(me.id)]).await;
    Ok(Json(json!({ "message": "muted successfully" })))
}

async fn unmute(State(app): State<App>, me: Me, Path(other): Path<i64>) -> Result<Json<Value>> {
    let ended = sqlx::query!("DELETE FROM user_mutes WHERE user_id = $1 AND muted_user_id = $2", me.id, other)
        .execute(&app.write)
        .await?;
    if ended.rows_affected() == 0 {
        return Err(invalid("not_muted", "not muted"));
    }
    app.cache.forget_tags(&[follows::found_by(me.id)]).await;
    Ok(Json(json!({ "message": "unmuted successfully" })))
}

/// For lists that are read page by page. Their cursor is the number of the next page, and a page that is
/// not full is the last one.
#[derive(Deserialize)]
pub struct PageCursor {
    cursor: Option<String>,
    limit: Option<i64>,
}

impl PageCursor {
    pub fn page(&self) -> i64 {
        self.cursor.as_deref().and_then(|page| page.parse().ok()).unwrap_or(1).clamp(1, 10_000)
    }

    pub fn limit(&self) -> i64 {
        self.limit.unwrap_or(20).clamp(1, 100)
    }

    pub fn offset(&self) -> i64 {
        (self.page() - 1) * self.limit()
    }

    pub fn next(&self, got: usize) -> NextPage {
        NextPage { next_cursor: (got as i64 >= self.limit()).then(|| (self.page() + 1).to_string()) }
    }
}

#[derive(Serialize)]
pub struct NextPage {
    #[serde(skip_serializing_if = "Option::is_none")]
    next_cursor: Option<String>,
}

#[derive(Serialize)]
struct MyPeople {
    data: Vec<PersonView>,
    meta: NextPage,
}

async fn blocked(State(app): State<App>, me: Me, Query(at): Query<PageCursor>) -> Result<Json<MyPeople>> {
    my_people(&app, me.id, at, "user_blocks", "blocker_id", "blocked_id").await
}

async fn muted(State(app): State<App>, me: Me, Query(at): Query<PageCursor>) -> Result<Json<MyPeople>> {
    my_people(&app, me.id, at, "user_mutes", "user_id", "muted_user_id").await
}

async fn my_people(app: &App, me: i64, at: PageCursor, table: &str, mine: &str, other: &str) -> Result<Json<MyPeople>> {
    let list = format!(
        "SELECT t.{other} FROM {table} t WHERE t.{mine} = $1 AND {}
        ORDER BY t.created_at DESC, t.{other} LIMIT $2 OFFSET $3",
        stays(&format!("t.{other}"))
    );
    let ids: Vec<i64> = sqlx::query_scalar(sqlx::AssertSqlSafe(list))
        .bind(me)
        .bind(at.limit())
        .bind(at.offset())
        .fetch_all(&app.read)
        .await?;
    Ok(Json(MyPeople { data: views(app, &ids).await?, meta: at.next(ids.len()) }))
}
