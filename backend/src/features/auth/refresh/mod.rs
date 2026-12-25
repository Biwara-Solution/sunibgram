use super::sign_in::{COOKIE, cookie, no_cookie, token};
use crate::{
    app::App,
    platform::{error::Result, limits::Limit, session},
};
use axum::{Json, extract::State};
use axum_extra::extract::cookie::CookieJar;
use serde_json::{Value, json};

const REFRESH: Limit = Limit::new("auth_refresh", 60, 60);

/// A new access token. It is null for someone who is not signed in: every visit asks this first, and that
/// is no error. A broken database is one, so the website does not sign people out for it.
pub(super) async fn refresh(State(app): State<App>, jar: CookieJar) -> Result<(CookieJar, Json<Value>)> {
    let signed_out = |jar| Ok((no_cookie(jar), Json(json!({ "access_token": null }))));
    let Some(secret) = jar.get(COOKIE).map(|cookie| cookie.value().to_owned()) else { return signed_out(jar) };
    let id = session::id_of(&secret);
    REFRESH.allow(&app.cache, &id).await?;
    let Some(user) = session::renew(&app, &id).await? else { return signed_out(jar) };
    let Some(token) = token(&app, user, id).await? else { return signed_out(jar) };
    Ok((jar.add(cookie(&app, secret)), Json(json!({ "access_token": token }))))
}
