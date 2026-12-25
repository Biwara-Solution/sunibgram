use crate::{
    app::App,
    features::auth::close_account,
    platform::{
        error::Result,
        http::{Json as Body, Me, Path},
    },
};
use axum::{extract::State, http::StatusCode};
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Reason {
    #[serde(default)]
    reason: String,
}

pub(super) async fn close(
    State(app): State<App>,
    me: Me,
    Path(user): Path<i64>,
    Body(sent): Body<Reason>,
) -> Result<StatusCode> {
    close_account::close(&app, me.id, user, &sent.reason).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn reopen(State(app): State<App>, Path(user): Path<i64>) -> Result<StatusCode> {
    close_account::reopen(&app, user).await?;
    Ok(StatusCode::NO_CONTENT)
}
