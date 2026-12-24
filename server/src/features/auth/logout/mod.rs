use super::sign_in::{COOKIE, no_cookie};
use crate::{
    app::App,
    platform::{error::Result, session},
};
use axum::{Json, extract::State};
use axum_extra::extract::cookie::CookieJar;
use serde_json::{Value, json};

pub(super) async fn logout(State(app): State<App>, jar: CookieJar) -> Result<(CookieJar, Json<Value>)> {
    if let Some(cookie) = jar.get(COOKIE) {
        session::end(&app, &session::id_of(cookie.value())).await?;
    }
    Ok((no_cookie(jar), Json(json!({ "message": "logged out successfully" }))))
}
