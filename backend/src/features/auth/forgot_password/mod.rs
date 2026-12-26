use super::{
    code::{self, Kind},
    password::set_password,
    rules::{check_password, check_twice, clean_email},
};
use crate::{
    app::App,
    features::people,
    platform::{error::Result, http},
};
use axum::{Json, extract::State};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
pub(super) struct Reset {
    email: String,
    code: String,
    new_password: String,
    confirm_password: String,
}

pub(super) async fn forgot_password(
    State(app): State<App>,
    http::Json(sent): http::Json<Reset>,
) -> Result<Json<Value>> {
    let email = clean_email(&sent.email);
    check_twice(&sent.new_password, &sent.confirm_password)?;
    check_password(&sent.new_password)?;
    code::confirm(&app, &email, &sent.code, Kind::ForgotPassword).await?;
    let user = sqlx::query_scalar!("SELECT user_id FROM users WHERE email = $1", email)
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(people::user_not_found)?;
    set_password(&app, user, &email, &sent.new_password, Kind::ForgotPassword, "").await?;
    Ok(Json(json!({ "message": "password reset successfully" })))
}
