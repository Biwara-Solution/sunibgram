//! Signing up, in and out, codes, passwords, and accounts that end.

mod change_password;
mod close_account;
mod delete_account;
mod forgot_password;
mod login;
mod register;
mod session;
mod verify_code;

use crate::support::{Answer, ORIGIN, PASSWORD, Person, Site, photo, post_id};
use axum::{
    body::Body,
    extract::Request,
    http::{Method, header},
};
use futures_util::future::join_all;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::time::Duration;
use sunibgram::{
    features::auth::{delete_old_codes, delete_old_sessions, keep_account},
    platform::files,
};

const NEW_PASSWORD: &str = "Another-pass2";

async fn open(site: &Site, path: &str, body: Value) -> Answer {
    site.send(Method::POST, path, None, None, Some(body)).await
}

async fn login(site: &Site, email: &str, password: &str) -> Answer {
    open(site, "/api/auth/login", json!({ "email": email, "password": password })).await
}

async fn refresh(site: &Site, secret: &str) -> Answer {
    site.send(Method::POST, "/api/auth/refresh", None, Some(secret), None).await
}

fn set_cookie(answer: &Answer) -> String {
    let cookie = answer.headers.get(header::SET_COOKIE).expect("a cookie");
    cookie.to_str().unwrap().to_owned()
}

fn secret(answer: &Answer) -> String {
    let cookie = set_cookie(answer);
    cookie.strip_prefix("sid=").unwrap().split(';').next().unwrap().to_owned()
}

async fn send_code(site: &Site, email: &str, kind: &str) -> Answer {
    open(site, "/api/verification/send", json!({ "email": email, "type": kind })).await
}

/// The code in the newest email to this address.
async fn mailed_code(site: &Site, email: &str) -> String {
    let emails = site.emails().await;
    let code = regex::Regex::new(r">(\d{6})</div>").unwrap();
    let mut bodies = emails.iter().rev().filter(|mail| mail["to"] == email).map(|mail| mail["body"].as_str().unwrap());
    bodies.find_map(|body| code.captures(body)).expect("a code")[1].to_owned()
}

async fn verify(site: &Site, email: &str, code: &str, kind: &str) -> Answer {
    open(site, "/api/verification/verify", json!({ "email": email, "code": code, "type": kind })).await
}

/// Asks for a code and verifies it.
async fn proven(site: &Site, email: &str, kind: &str) -> String {
    send_code(site, email, kind).await.ok();
    let code = mailed_code(site, email).await;
    verify(site, email, &code, kind).await.ok();
    code
}

/// A code that is not the right one.
fn other_than(code: &str) -> &'static str {
    if code == "000000" { "111111" } else { "000000" }
}

async fn register(site: &Site, email: &str, username: &str, code: &str, change: (&str, &str), files: bool) -> Answer {
    let mut fields = vec![
        ("email", email),
        ("name", "New Student"),
        ("username", username),
        ("password", PASSWORD),
        ("confirm_password", PASSWORD),
        ("gender", "female"),
        ("faculty_id", "1"),
        ("faculty_location_id", "2"),
        ("terms_accepted", "true"),
        ("code", code),
    ];
    for field in &mut fields {
        if field.0 == change.0 {
            field.1 = change.1;
        }
    }
    let picture = photo();
    let photos = [("avatar", "a.png", picture.as_slice()), ("banner", "b.png", picture.as_slice())];
    let files: &[_] = if files { &photos } else { &[] };
    site.form(Method::POST, "/api/auth/register", None, &fields, files).await
}

async fn count(site: &Site, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(site.db()).await.unwrap()
}
