use super::account::has_username;
use crate::{
    app::App,
    features::people::rules::check_username,
    platform::{error::Result, http::Query},
};
use axum::{Json, extract::State};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
pub(super) struct Wanted {
    #[serde(default)]
    username: String,
}

pub(super) async fn username_available(State(app): State<App>, Query(wanted): Query<Wanted>) -> Result<Json<Value>> {
    let username = wanted.username.trim();
    check_username(username)?;
    Ok(Json(json!({ "available": !has_username(&app, username).await? })))
}
