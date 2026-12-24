use super::login::account_closed;
use crate::{
    app::App,
    platform::{
        error::Result,
        session::{self, Claims},
    },
};
use axum_extra::extract::cookie::{Cookie, CookieJar};

pub(super) const COOKIE: &str = "sid";

pub(super) fn cookie(app: &App, secret: String) -> Cookie<'static> {
    let secure = if app.config.secure_cookie { "; Secure" } else { "" };
    let lasts = app.config.session_lasts.as_secs();
    Cookie::parse(format!("{COOKIE}={secret}; Path=/; HttpOnly; SameSite=Lax; Max-Age={lasts}{secure}"))
        .expect("a cookie that we wrote")
}

pub(super) fn no_cookie(jar: CookieJar) -> CookieJar {
    jar.remove(Cookie::build(COOKIE).path("/"))
}

pub(super) async fn token(app: &App, user: i64, session: String) -> Result<Option<String>> {
    let found = sqlx::query!(
        "SELECT u.user_name, u.email, u.role_id, r.name AS role_name
        FROM users u JOIN roles r ON r.role_id = u.role_id WHERE u.user_id = $1",
        user
    )
    .fetch_optional(&app.write)
    .await?;
    let Some(found) = found else { return Ok(None) };
    let claims = Claims {
        user_id: user,
        username: found.user_name,
        email: found.email,
        role_id: found.role_id,
        role_name: found.role_name,
        sid: session,
        iss: String::new(),
        iat: 0,
        exp: 0,
    };
    session::sign(app, claims).map(Some)
}

pub(super) async fn open_session(app: &App, jar: CookieJar, user: i64) -> Result<(CookieJar, String)> {
    let secret = session::new_secret();
    let id = session::id_of(&secret);
    if !session::open(app, user, &id).await? {
        return Err(account_closed());
    }
    let token = token(app, user, id).await?.ok_or_else(account_closed)?;
    Ok((jar.add(cookie(app, secret)), token))
}
