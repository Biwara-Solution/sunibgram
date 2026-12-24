use super::{
    code::{self, Kind},
    password::set_password,
    rules::{check_password, check_twice},
};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{self, Me},
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
pub(super) struct NewPassword {
    new_password: String,
    confirm_password: String,
}

pub(super) async fn change_password(
    State(app): State<App>,
    me: Me,
    http::Json(sent): http::Json<NewPassword>,
) -> Result<Json<Value>> {
    check_twice(&sent.new_password, &sent.confirm_password)?;
    check_password(&sent.new_password)?;
    code::verified(&app, &me.claims.email, Kind::ChangePassword).await?;
    let (email, session) = (&me.claims.email, &me.claims.sid);
    set_password(&app, me.id, email, &sent.new_password, Kind::ChangePassword, session).await?;
    Ok(Json(json!({ "message": "password changed successfully" })))
}
