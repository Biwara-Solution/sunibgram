use super::{block::exists, following};
use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::{Me, Path},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};

pub(super) async fn mute(State(app): State<App>, me: Me, Path(other): Path<i64>) -> Result<Json<Value>> {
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
    app.cache.forget_tags(&[following::found_by(me.id)]).await;
    Ok(Json(json!({ "message": "muted successfully" })))
}

pub(super) async fn unmute(State(app): State<App>, me: Me, Path(other): Path<i64>) -> Result<Json<Value>> {
    let ended = sqlx::query!("DELETE FROM user_mutes WHERE user_id = $1 AND muted_user_id = $2", me.id, other)
        .execute(&app.write)
        .await?;
    if ended.rows_affected() == 0 {
        return Err(invalid("not_muted", "not muted"));
    }
    app.cache.forget_tags(&[following::found_by(me.id)]).await;
    Ok(Json(json!({ "message": "unmuted successfully" })))
}
