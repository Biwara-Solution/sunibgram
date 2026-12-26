use super::post::{POST, find_own};
use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::{Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde_json::Value;

pub(super) async fn pin(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let own = find_own(&app, me.id, id).await?;
    if own.kind != POST || own.is_day_post() {
        return Err(invalid("cannot_pin", "only a post that stays can be pinned"));
    }
    sqlx::query!("UPDATE users SET pinned_thread_id = $2 WHERE user_id = $1", me.id, id).execute(&app.write).await?;
    done("pinned successfully")
}

pub(super) async fn unpin(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    sqlx::query!("UPDATE users SET pinned_thread_id = NULL WHERE user_id = $1 AND pinned_thread_id = $2", me.id, id)
        .execute(&app.write)
        .await?;
    done("unpinned successfully")
}
