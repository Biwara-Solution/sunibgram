use super::following::{connect, take_request};
use crate::{
    app::App,
    features::activity::{self, kind::Kind},
    platform::{
        error::{Result, not_found},
        http::{Me, Path},
    },
};
use axum::{Json, extract::State};
use serde_json::{Value, json};

pub(super) fn request_not_found() -> crate::platform::error::Error {
    not_found("request_not_found", "request not found")
}

pub(super) async fn accept(State(app): State<App>, me: Me, Path(requester): Path<i64>) -> Result<Json<Value>> {
    accept_request(&app, me.id, requester).await?;
    Ok(Json(json!({ "message": "request accepted successfully" })))
}

pub async fn accept_request(app: &App, me: i64, requester: i64) -> Result<()> {
    connect(app, requester, me, true).await?;
    activity::tell(app, Kind::FollowAccepted, me, requester, [requester]);
    Ok(())
}

pub(super) async fn decline(State(app): State<App>, me: Me, Path(requester): Path<i64>) -> Result<Json<Value>> {
    let mut change = app.write.begin().await?;
    if !take_request(&mut change, requester, me.id).await? {
        return Err(request_not_found());
    }
    change.commit().await?;
    Ok(Json(json!({ "message": "request declined successfully" })))
}

/// The private accounts that still have to answer, so every Follow button in the app can say so.
pub(super) async fn requested(State(app): State<App>, me: Me) -> Result<Json<Value>> {
    let ids = sqlx::query_scalar!("SELECT target_id FROM follow_requests WHERE requester_id = $1", me.id)
        .fetch_all(&app.write)
        .await?;
    Ok(Json(json!({ "user_ids": ids })))
}
