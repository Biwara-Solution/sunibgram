use super::{following, person::user_not_found};
use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::{Me, Path},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};

pub(super) async fn exists(app: &App, user: i64) -> Result<()> {
    let there = sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM users WHERE user_id = $1 AND delete_after IS NULL) AS "there!""#,
        user
    )
    .fetch_one(&app.read)
    .await?;
    if there { Ok(()) } else { Err(user_not_found()) }
}

pub(super) async fn block(State(app): State<App>, me: Me, Path(other): Path<i64>) -> Result<Json<Value>> {
    if me.id == other {
        return Err(invalid("block_self", "cannot block yourself"));
    }
    exists(&app, other).await?;
    let mut change = app.write.begin().await?;
    following::hold(&mut change, me.id, other).await?;
    let made = sqlx::query!(
        "INSERT INTO user_blocks (blocker_id, blocked_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        me.id,
        other
    )
    .execute(&mut *change)
    .await?;
    if made.rows_affected() == 0 {
        return Err(invalid("already_blocked", "already blocked"));
    }
    following::cut(&mut change, me.id, other).await?;
    following::cut(&mut change, other, me.id).await?;
    change.commit().await?;
    changed(&app, me.id, other).await;
    Ok(Json(json!({ "message": "blocked successfully" })))
}

pub(super) async fn unblock(State(app): State<App>, me: Me, Path(other): Path<i64>) -> Result<Json<Value>> {
    let ended = sqlx::query!("DELETE FROM user_blocks WHERE blocker_id = $1 AND blocked_id = $2", me.id, other)
        .execute(&app.write)
        .await?;
    if ended.rows_affected() == 0 {
        return Err(invalid("not_blocked", "not blocked"));
    }
    changed(&app, me.id, other).await;
    Ok(Json(json!({ "message": "unblocked successfully" })))
}

/// An open conversation of the two shows at once whether they can write.
async fn changed(app: &App, one: i64, other: i64) {
    app.cache.forget_tags(&[following::found_by(one), following::found_by(other)]).await;
    let pair = format!("{}:{}", one.min(other), one.max(other));
    let room =
        sqlx::query_scalar!("SELECT room_id FROM chat_rooms WHERE pair_key = $1", pair).fetch_optional(&app.read).await;
    if let Ok(Some(room)) = room {
        app.live.send(&[one, other], "room:changed", json!({ "room_id": room })).await;
    }
}
