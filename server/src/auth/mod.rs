//! Accounts: signing up, signing in and out, passwords. The secret of a session is only in a cookie that
//! scripts cannot read. The website keeps the access token in memory and asks for a new one with the cookie.

use axum::{
    Json, Router,
    extract::{Request, State},
    http::{HeaderMap, StatusCode, header},
    middleware::{Next, from_fn_with_state},
    response::Response,
    routing::{delete, get, post, put},
};
use axum_extra::extract::cookie::{Cookie, CookieJar};
use chrono::NaiveDate;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;

use self::codes::Kind;
use crate::{
    app::App,
    core::{
        cache::DAY,
        error::{Error, Result, forbidden, invalid, refused_by},
        files::{Place, check_image},
        http::{self, ClientIp, Form, Me, Query},
        limits::Limit,
        session::{self, Claims},
        text,
    },
    people::profile::{
        check_bio, check_birthday, check_campus, check_faculty, check_name, check_username, username_taken,
    },
};

pub mod codes;
pub mod leaving;

const COOKIE: &str = "sid";

const FROM_ADDRESS: Limit = Limit::new("auth_ip", 3000, 5 * 60);
const REFRESH: Limit = Limit::new("auth_refresh", 60, 60);
const WRONG_LOGIN: Limit = Limit::new("login_fail", 10, 15 * 60);
const ALERTS: Limit = Limit::new("login_alerts", 5, 24 * 60 * 60);

/// Routes for people who are not signed in.
pub fn open_routes(app: &App) -> Router<App> {
    Router::new()
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        .route("/auth/forgot-password", post(forgot_password))
        .route("/auth/username-available", get(username_available))
        .layer(from_fn_with_state(app.clone(), few_from_one_address))
        .route("/auth/refresh", post(refresh))
        .route("/auth/logout", post(logout))
        .layer(from_fn_with_state(app.clone(), own_pages))
        .merge(codes::routes())
}

pub fn routes() -> Router<App> {
    Router::new()
        .route("/auth/change-password", put(change_password))
        .route("/auth/account", delete(leaving::start_deletion))
}

async fn few_from_one_address(State(app): State<App>, ip: ClientIp, request: Request, next: Next) -> Result<Response> {
    FROM_ADDRESS.allow(&app.cache, ip.0).await?;
    Ok(next.run(request).await)
}

/// Refuses other websites. A form there could sign a visitor in to an account of someone else. Browsers
/// name the page in Origin with every POST, and nothing but a browser has cookies to misuse.
async fn own_pages(State(app): State<App>, request: Request, next: Next) -> Result<Response> {
    if let Some(origin) = request.headers().get(header::ORIGIN)
        && !app.config.allowed_origins.iter().any(|own| own.as_bytes() == origin.as_bytes())
    {
        return Err(forbidden("foreign_page", "forbidden"));
    }
    Ok(next.run(request).await)
}

// Rules -----------------------------------------------------------------------------------------

pub fn clean_email(email: &str) -> String {
    email.trim().to_lowercase()
}

pub fn check_email(email: &str) -> Result<()> {
    if email.is_empty() {
        return Err(invalid("email_required", "email is required"));
    }
    match email.strip_suffix("@binus.ac.id") {
        Some(name) if !name.is_empty() && !name.contains(|c: char| c == '@' || c.is_whitespace()) => Ok(()),
        _ => Err(invalid("email_domain", "email must use @binus.ac.id domain")),
    }
}

pub fn check_password(password: &str) -> Result<()> {
    if text::length(password) < 10 {
        return Err(invalid("password_too_short", "password must be at least 10 characters"));
    }
    // bcrypt reads no further, so the rest would look safe and do nothing.
    if password.len() > 72 {
        return Err(invalid("password_too_long", "password must be 72 characters or less"));
    }
    let has = |kind: fn(&u8) -> bool| password.as_bytes().iter().any(kind);
    if !(has(u8::is_ascii_uppercase) && has(u8::is_ascii_lowercase) && has(u8::is_ascii_digit)) {
        return Err(invalid("password_too_simple", "password must contain uppercase, lowercase, and digit"));
    }
    Ok(())
}

fn check_twice(password: &str, again: &str) -> Result<()> {
    if password != again {
        return Err(invalid("passwords_differ", "password and confirm password do not match"));
    }
    Ok(())
}

pub fn email_taken() -> Error {
    invalid("email_taken", "email already registered")
}

fn account_closed() -> Error {
    forbidden("account_closed", "this account is closed")
}

fn wrong_login() -> Error {
    Error::new(StatusCode::UNAUTHORIZED, "wrong_login", "wrong email or password")
}

// Sessions --------------------------------------------------------------------------------------

fn cookie(app: &App, secret: String) -> Cookie<'static> {
    let secure = if app.config.secure_cookie { "; Secure" } else { "" };
    let lasts = app.config.session_lasts.as_secs();
    Cookie::parse(format!("{COOKIE}={secret}; Path=/; HttpOnly; SameSite=Lax; Max-Age={lasts}{secure}"))
        .expect("a cookie that we wrote")
}

fn no_cookie(jar: CookieJar) -> CookieJar {
    jar.remove(Cookie::build(COOKIE).path("/"))
}

async fn token(app: &App, user: i64, session: String) -> Result<Option<String>> {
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

async fn open_session(app: &App, jar: CookieJar, user: i64) -> Result<(CookieJar, String)> {
    let secret = session::new_secret();
    let id = session::id_of(&secret);
    if !session::open(app, user, &id).await? {
        return Err(account_closed());
    }
    let token = token(app, user, id).await?.ok_or_else(account_closed)?;
    Ok((jar.add(cookie(app, secret)), token))
}

/// A new access token. It is null for someone who is not signed in: every visit asks this first, and that
/// is no error. A broken database is one, so the website does not sign people out for it.
async fn refresh(State(app): State<App>, jar: CookieJar) -> Result<(CookieJar, Json<Value>)> {
    let signed_out = |jar| Ok((no_cookie(jar), Json(json!({ "access_token": null }))));
    let Some(secret) = jar.get(COOKIE).map(|cookie| cookie.value().to_owned()) else { return signed_out(jar) };
    let id = session::id_of(&secret);
    REFRESH.allow(&app.cache, &id).await?;
    let Some(user) = session::renew(&app, &id).await? else { return signed_out(jar) };
    let Some(token) = token(&app, user, id).await? else { return signed_out(jar) };
    Ok((jar.add(cookie(&app, secret)), Json(json!({ "access_token": token }))))
}

async fn logout(State(app): State<App>, jar: CookieJar) -> Result<(CookieJar, Json<Value>)> {
    if let Some(cookie) = jar.get(COOKIE) {
        session::end(&app, &session::id_of(cookie.value())).await?;
    }
    Ok((no_cookie(jar), Json(json!({ "message": "logged out successfully" }))))
}

#[derive(Deserialize)]
struct Login {
    email: String,
    password: String,
}

async fn login(
    State(app): State<App>,
    ip: ClientIp,
    jar: CookieJar,
    headers: HeaderMap,
    http::Json(sent): http::Json<Login>,
) -> Result<(CookieJar, Json<Value>)> {
    let email = clean_email(&sent.email);
    // Counted for each account and address, so guessing from elsewhere does not lock the owner out.
    let attempt = format!("{email}:{}", ip.0);
    WRONG_LOGIN.check(&app.cache, &attempt).await?;
    let user = sqlx::query!(
        r#"SELECT user_id, password, closed_at IS NOT NULL AS "closed!", delete_after IS NOT NULL AS "leaving!"
        FROM users WHERE email = $1"#,
        email
    )
    .fetch_optional(&app.write)
    .await?;
    let fits = match &user {
        Some(user) => session::password_fits(&sent.password, &user.password).await?,
        None => false,
    };
    let Some(user) = user.filter(|_| fits) else {
        WRONG_LOGIN.failed(&app.cache, &attempt).await;
        return Err(wrong_login());
    };
    if user.closed {
        return Err(account_closed());
    }
    if user.leaving && !leaving::keep(&app, user.user_id).await? {
        return Err(wrong_login()); // the job is deleting it right now
    }
    let (jar, token) = open_session(&app, jar, user.user_id).await?;
    let device = headers.get(header::USER_AGENT).and_then(|device| device.to_str().ok()).unwrap_or_default();
    alert(&app, &email, device, &ip.0).await;
    // "kept" says that this login stopped the deletion of the account.
    Ok((jar, Json(json!({ "access_token": token, "kept": user.leaving }))))
}

/// Tells the owner about a sign-in. Once a day for the same device and address, and five a day in all,
/// because the one who signs in writes the name of the device.
async fn alert(app: &App, email: &str, device: &str, ip: &str) {
    let device = if device.trim().is_empty() { "Unknown device" } else { device };
    let key = format!("login_alert:{}", hex::encode(Sha256::digest(format!("{email}|{device}|{ip}"))));
    if matches!(app.cache.set_new(&key, &1, DAY).await, Ok(false)) || ALERTS.allow(&app.cache, email).await.is_err() {
        return;
    }
    if app.mail.login_alert(email, device, ip).await.is_err() {
        tracing::error!("the email about a sign-in is not sent");
    }
}

// Accounts --------------------------------------------------------------------------------------

#[derive(Deserialize)]
struct Wanted {
    #[serde(default)]
    username: String,
}

async fn username_available(State(app): State<App>, Query(wanted): Query<Wanted>) -> Result<Json<Value>> {
    let username = wanted.username.trim();
    check_username(username)?;
    Ok(Json(json!({ "available": !has_username(&app, username).await? })))
}

async fn has_username(app: &App, username: &str) -> Result<bool> {
    Ok(sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM users WHERE lower(user_name) = lower($1)) AS "there!""#,
        username
    )
    .fetch_one(&app.write)
    .await?)
}

pub async fn has_email(app: &App, email: &str) -> Result<bool> {
    Ok(sqlx::query_scalar!(r#"SELECT EXISTS (SELECT 1 FROM users WHERE email = $1) AS "there!""#, email)
        .fetch_one(&app.write)
        .await?)
}

/// What a new account starts with.
#[derive(Default)]
pub struct NewAccount<'a> {
    pub name: &'a str,
    pub username: &'a str,
    pub email: &'a str,
    /// Hashed.
    pub password: &'a str,
    pub role: &'a str,
    pub faculty: Option<i64>,
    pub campus: Option<i64>,
    pub gender: Option<&'a str>,
    pub birthday: Option<NaiveDate>,
    pub bio: &'a str,
    pub avatar: &'a str,
    pub banner: &'a str,
    pub onboarded: bool,
}

/// Every account has a profile and settings, so no query has to think about one without.
pub async fn add_account(db: &mut PgConnection, new: &NewAccount<'_>) -> Result<i64> {
    let added = sqlx::query_scalar!(
        r#"WITH person AS (
            INSERT INTO users (name, user_name, email, password, role_id, faculty_id, terms_accepted, onboarding_completed)
            SELECT $1, $2, $3, $4, role_id, $6, true, $13 FROM roles WHERE name = $5
            RETURNING user_id
        ), profile AS (
            INSERT INTO user_profiles
                (user_id, faculty_location_id, gender, birthday_date, bio, avatar_object_name, banner_object_name)
            SELECT user_id, $7, $8, $9, $10, $11, $12 FROM person
        ), settings AS (
            INSERT INTO user_settings (user_id) SELECT user_id FROM person
        )
        SELECT user_id AS "user_id!" FROM person"#,
        new.name,
        new.username,
        new.email,
        new.password,
        new.role,
        new.faculty,
        new.campus,
        new.gender.unwrap_or("prefer_not_to_say"),
        new.birthday,
        new.bio,
        new.avatar,
        new.banner,
        new.onboarded
    )
    .fetch_one(db)
    .await;
    added.map_err(|error| match refused_by(&error) {
        Some("uq_users_email") => email_taken(),
        Some("uq_users_user_name") => username_taken(),
        _ => error.into(),
    })
}

async fn register(State(app): State<App>, jar: CookieJar, form: Form) -> Result<(StatusCode, CookieJar, Json<Value>)> {
    let needed =
        |name: &'static str| form.number(name)?.ok_or_else(|| invalid("bad_request", format!("{name} is required")));
    let email = clean_email(form.text("email"));
    let (name, username) = (form.text("name").trim(), form.text("username").trim());
    let (password, bio) = (form.text("password"), form.text("bio").trim());
    let gender = form.text("gender").trim().to_lowercase();
    let birthday = match form.text("birthday_date") {
        "" => None,
        day => Some(text::read_date(day, "birthday_date")?),
    };
    let (faculty, campus) = (needed("faculty_id")?, needed("faculty_location_id")?);

    check_twice(password, form.text("confirm_password"))?;
    check_name(name)?;
    check_username(username)?;
    check_email(&email)?;
    check_password(password)?;
    if form.text("terms_accepted") != "true" {
        return Err(invalid("terms_required", "you must accept the terms and conditions"));
    }
    if !matches!(gender.as_str(), "male" | "female" | "other" | "prefer_not_to_say") {
        return Err(invalid("bad_request", "gender must be one of: male, female, other, prefer_not_to_say"));
    }
    if let Some(day) = birthday {
        check_birthday(day)?;
    }
    check_bio(bio)?;
    check_faculty(&app, faculty).await?;
    check_campus(&app, campus).await?;
    let (avatar, banner) = (form.file("avatar"), form.file("banner"));
    for photo in [avatar, banner].into_iter().flatten() {
        check_image(photo)?;
    }
    codes::confirm(&app, &email, form.text("code"), Kind::Register).await?;
    if has_email(&app, &email).await? {
        return Err(email_taken());
    }
    if has_username(&app, username).await? {
        return Err(username_taken());
    }

    let password = session::hash_password(password).await?;
    // The photos first: a slow upload must not hold a transaction open.
    let mut stored = Vec::new();
    for (place, photo) in [(Place::Avatar, avatar), (Place::Banner, banner)] {
        let name = match photo {
            None => String::new(),
            Some(photo) => match app.files.store(place, photo).await {
                Ok(name) => name,
                Err(error) => {
                    app.files.drop(&stored).await;
                    return Err(error);
                }
            },
        };
        stored.push(name);
    }
    let new = NewAccount {
        name,
        username,
        email: &email,
        password: &password,
        role: "user",
        faculty: Some(faculty),
        campus: Some(campus),
        gender: Some(&gender),
        birthday,
        bio,
        avatar: &stored[0],
        banner: &stored[1],
        onboarded: false,
    };
    let added = async {
        let mut change = app.write.begin().await?;
        let user = add_account(&mut change, &new).await?;
        codes::used_up(&mut change, &email, Kind::Register).await?;
        change.commit().await?;
        Result::Ok(user)
    };
    let user = match added.await {
        Ok(user) => user,
        Err(error) => {
            stored.retain(|name| !name.is_empty());
            app.files.drop(&stored).await;
            return Err(error);
        }
    };
    // The account exists from here on. Without a session the person logs in by hand.
    let (jar, token) = match open_session(&app, jar.clone(), user).await {
        Ok((jar, token)) => (jar, Some(token)),
        Err(_) => (jar, None),
    };
    Ok((StatusCode::CREATED, jar, Json(json!({ "access_token": token }))))
}

// Passwords -------------------------------------------------------------------------------------

/// Changes a password that a verified code allows, and signs out every session but one.
async fn set_password(app: &App, user: i64, email: &str, password: &str, code: Kind, except: &str) -> Result<()> {
    let password = session::hash_password(password).await?;
    let mut change = app.write.begin().await?;
    let changed = sqlx::query!("UPDATE users SET password = $1, updated_at = now() WHERE user_id = $2", password, user)
        .execute(&mut *change)
        .await?;
    if changed.rows_affected() == 0 {
        return Err(crate::people::user_not_found());
    }
    codes::used_up(&mut change, email, code).await?;
    // In the same change, so the password is never new while a stranger is still signed in.
    let ended = sqlx::query_scalar!("DELETE FROM sessions WHERE user_id = $1 AND id <> $2 RETURNING id", user, except)
        .fetch_all(&mut *change)
        .await?;
    change.commit().await?;
    session::forget(app, ended).await;
    // Again: somebody can sign in with the old password up to the moment it changes.
    session::end_all(app, user, except).await
}

#[derive(Deserialize)]
struct NewPassword {
    new_password: String,
    confirm_password: String,
}

async fn change_password(
    State(app): State<App>,
    me: Me,
    http::Json(sent): http::Json<NewPassword>,
) -> Result<Json<Value>> {
    check_twice(&sent.new_password, &sent.confirm_password)?;
    check_password(&sent.new_password)?;
    codes::verified(&app, &me.claims.email, Kind::ChangePassword).await?;
    let (email, session) = (&me.claims.email, &me.claims.sid);
    set_password(&app, me.id, email, &sent.new_password, Kind::ChangePassword, session).await?;
    Ok(Json(json!({ "message": "password changed successfully" })))
}

#[derive(Deserialize)]
struct Reset {
    email: String,
    code: String,
    new_password: String,
    confirm_password: String,
}

async fn forgot_password(State(app): State<App>, http::Json(sent): http::Json<Reset>) -> Result<Json<Value>> {
    let email = clean_email(&sent.email);
    check_twice(&sent.new_password, &sent.confirm_password)?;
    check_password(&sent.new_password)?;
    codes::confirm(&app, &email, &sent.code, Kind::ForgotPassword).await?;
    let user = sqlx::query_scalar!("SELECT user_id FROM users WHERE email = $1", email)
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(crate::people::user_not_found)?;
    set_password(&app, user, &email, &sent.new_password, Kind::ForgotPassword, "").await?;
    Ok(Json(json!({ "message": "password reset successfully" })))
}

/// Sessions that nobody uses any more.
pub async fn delete_old_sessions(app: App) -> Result<()> {
    sqlx::query!("DELETE FROM sessions WHERE valid_until < now()").execute(&app.write).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emails_are_from_binus() {
        assert!(check_email("sari.putri@binus.ac.id").is_ok());
        for wrong in
            ["", "@binus.ac.id", "sari@gmail.com", "sari@x@binus.ac.id", "sari@binus.ac.id.evil.com", "a b@binus.ac.id"]
        {
            assert!(check_email(wrong).is_err(), "{wrong}");
        }
        assert_eq!(clean_email("  Sari@BINUS.ac.id "), "sari@binus.ac.id");
    }

    #[test]
    fn passwords_need_three_kinds_of_letters() {
        assert!(check_password("Password12").is_ok());
        for wrong in ["Short1", "password12", "PASSWORD12", "Passwordab", &"Aa1".repeat(25)] {
            assert!(check_password(wrong).is_err(), "{wrong}");
        }
    }
}
