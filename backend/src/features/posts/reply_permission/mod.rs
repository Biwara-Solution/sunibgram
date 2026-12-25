use super::{
    content::check_reply_permission,
    post::{POST, find_own, forget},
};
use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::{Json as Body, Me, Path},
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
pub(super) struct WhoCanReply {
    reply_permission: String,
}

pub(super) async fn set_reply_permission(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Body(wish): Body<WhoCanReply>,
) -> Result<Json<Value>> {
    check_reply_permission(&wish.reply_permission)?;
    let own = find_own(&app, me.id, id).await?;
    if own.kind != POST {
        return Err(invalid("bad_request", "reply_permission can only be set on root threads"));
    }
    if own.community_id.is_some() {
        return Err(invalid("bad_request", "members can reply in a community"));
    }
    sqlx::query!("UPDATE threads SET reply_permission = $2 WHERE thread_id = $1", id, wish.reply_permission)
        .execute(&app.write)
        .await?;
    forget(&app, &[id]).await;
    Ok(Json(json!({ "message": "reply permission updated successfully" })))
}
