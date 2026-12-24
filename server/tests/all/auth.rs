//! Signing up, in and out, codes, passwords, and accounts that end.

use axum::{
    body::Body,
    extract::Request,
    http::{Method, header},
};
use futures_util::future::join_all;
use serde_json::{Value, json};
use sqlx::PgPool;
use sunibgram::{
    auth::{codes, delete_old_sessions, leaving},
    core::{files, session},
};

use crate::site::{Answer, ORIGIN, PASSWORD, Person, Site, photo, post_id};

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

#[sqlx::test(migrations = "./migrations")]
async fn a_student_signs_up_with_a_code_and_is_signed_in(db: PgPool) {
    let site = Site::new(db).await;
    let email = "ana.new@binus.ac.id";
    send_code(&site, "ana@gmail.com", "REGISTER").await.refused(400, "email_domain");
    send_code(&site, email, "REGISTER").await.ok();
    let code = mailed_code(&site, email).await;
    register(&site, email, "ana_new", &code, ("", ""), false).await.refused(400, "code_not_verified");
    verify(&site, email, other_than(&code), "REGISTER").await.refused(400, "wrong_code");
    verify(&site, email, &code, "REGISTER").await.ok();
    register(&site, email, "ana_new", other_than(&code), ("", ""), false).await.refused(400, "wrong_code");
    for (change, refusal) in [
        (("terms_accepted", "false"), "terms_required"),
        (("confirm_password", "Secret-pass2"), "passwords_differ"),
        (("faculty_id", "999"), "faculty_not_found"),
        // "All regions" is for events only.
        (("faculty_location_id", "1"), "campus_not_found"),
    ] {
        register(&site, email, "ana_new", &code, change, true).await.refused(400, refusal);
    }
    assert!(site.stored.names().is_empty(), "a refused form stores nothing");

    let answer = register(&site, " Ana.New@BINUS.ac.id ", "ana_new", &code, ("", ""), true).await;
    assert_eq!(answer.status.as_u16(), 201, "{}", answer.body);
    assert!(answer.body["access_token"].is_string());
    let cookie = set_cookie(&answer);
    for part in ["HttpOnly", "SameSite=Lax", "Path=/", "Max-Age=604800"] {
        assert!(cookie.contains(part), "{cookie}");
    }
    assert!(!cookie.contains("Secure"));
    assert!(site.stored.names().iter().any(|name| name.starts_with("media/avatar/")), "{:?}", site.stored.names());
    assert_eq!(count(&site, "SELECT count(*) FROM verification_codes").await, 0, "a code works once");
    let free = site.send(Method::GET, "/api/auth/username-available?username=ANA_New", None, None, None).await.ok();
    assert_eq!(free["available"], false);
    send_code(&site, email, "REGISTER").await.refused(400, "email_taken");
}

#[sqlx::test(migrations = "./migrations")]
async fn two_sign_ups_at_once_make_one_account_and_leave_no_photos(db: PgPool) {
    let site = Site::new(db).await;
    let email = "twice@binus.ac.id";
    let code = proven(&site, email, "REGISTER").await;
    let (one, two) = tokio::join!(
        register(&site, email, "first_one", &code, ("", ""), true),
        register(&site, email, "second_one", &code, ("", ""), true),
    );
    assert_eq!([&one, &two].iter().filter(|answer| answer.status.is_success()).count(), 1);
    assert_eq!(count(&site, "SELECT count(*) FROM users").await, 1);
    assert_eq!(site.stored.names().len(), 2, "only the photos of the account that exists: {:?}", site.stored.names());
}

#[sqlx::test(migrations = "./migrations")]
async fn a_token_does_not_renew_itself_and_logout_ends_the_session(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    login(&site, &ana.email, "Wrong-pass1").await.refused(401, "wrong_login");
    login(&site, "nobody@binus.ac.id", PASSWORD).await.refused(401, "wrong_login");
    let answer = login(&site, " ANA@binus.ac.id", PASSWORD).await;
    let phone = secret(&answer);
    let body = answer.ok();
    assert_eq!(body["kept"], false);
    let token = body["access_token"].as_str().unwrap();
    let claims = session::read_token("a secret for tests", token).unwrap();
    assert_eq!(claims.sid, session::id_of(&phone));
    let stored: String =
        sqlx::query_scalar("SELECT string_agg(id, ' ') FROM sessions").fetch_one(site.db()).await.unwrap();
    assert!(!stored.contains(&phone), "the database keeps only a hash");
    assert_eq!(refresh(&site, &claims.sid).await.ok()["access_token"], Value::Null);

    assert!(refresh(&site, &phone).await.ok()["access_token"].is_string());
    let nobody = site.send(Method::POST, "/api/auth/refresh", None, None, None).await.ok();
    assert_eq!(nobody["access_token"], Value::Null);

    site.send(Method::GET, "/api/user-settings/me", Some(token), None, None).await.ok();
    site.send(Method::POST, "/api/auth/logout", None, Some(&phone), None).await.ok();
    site.send(Method::GET, "/api/user-settings/me", Some(token), None, None).await.refused(401, "signed_out");
    let after = refresh(&site, &phone).await;
    assert!(set_cookie(&after).contains("Max-Age=0"), "{}", set_cookie(&after));
    assert_eq!(after.ok()["access_token"], Value::Null);
    site.get("/api/user-settings/me", &ana).await.ok();
}

#[sqlx::test(migrations = "./migrations")]
async fn a_session_ends_after_90_days_however_often_it_is_used(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    sqlx::query("UPDATE sessions SET created_at = now() - interval '89 days'").execute(site.db()).await.unwrap();
    assert!(refresh(&site, &ana.secret).await.ok()["access_token"].is_string());
    let late: bool = sqlx::query_scalar("SELECT valid_until <= created_at + interval '90 days' FROM sessions")
        .fetch_one(site.db())
        .await
        .unwrap();
    assert!(late, "the end does not move past 90 days");
    sqlx::query("UPDATE sessions SET valid_until = now() - interval '1 minute'").execute(site.db()).await.unwrap();
    assert_eq!(refresh(&site, &ana.secret).await.ok()["access_token"], Value::Null);
    delete_old_sessions(site.app.clone()).await.unwrap();
    assert_eq!(count(&site, "SELECT count(*) FROM sessions").await, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn another_website_cannot_sign_a_visitor_in_or_out(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    for path in
        ["/api/auth/login", "/api/auth/register", "/api/auth/forgot-password", "/api/auth/refresh", "/api/auth/logout"]
    {
        let request = Request::builder()
            .method(Method::POST)
            .uri(path)
            .header(header::ORIGIN, "http://evil.test")
            .header(header::COOKIE, format!("sid={}", ana.secret))
            .body(Body::empty())
            .unwrap();
        site.ask(request).await.refused(403, "foreign_page");
    }
    site.get("/api/user-settings/me", &ana).await.ok();
    // Nothing but a browser has cookies to misuse, and a browser always names its page.
    let request = Request::builder()
        .method(Method::POST)
        .uri("/api/auth/refresh")
        .header(header::COOKIE, format!("sid={}", ana.secret))
        .body(Body::empty())
        .unwrap();
    assert!(site.ask(request).await.ok()["access_token"].is_string());
    let own = Request::builder()
        .method(Method::POST)
        .uri("/api/auth/logout")
        .header(header::ORIGIN, ORIGIN)
        .body(Body::empty())
        .unwrap();
    site.ask(own).await.ok();
}

#[sqlx::test(migrations = "./migrations")]
async fn ten_wrong_passwords_close_the_door_for_a_quarter_of_an_hour(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    for _ in 0..10 {
        login(&site, &ana.email, "Wrong-pass1").await.refused(401, "wrong_login");
    }
    let refused = login(&site, &ana.email, PASSWORD).await;
    assert!(refused.headers.contains_key(header::RETRY_AFTER));
    refused.refused(429, "too_many");
    login(&site, &bella.email, PASSWORD).await.ok();
}

#[sqlx::test(migrations = "./migrations")]
async fn wrong_passwords_at_the_same_moment_are_limited_too(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let guesses = join_all((0..30).map(|_| login(&site, &ana.email, "Wrong-pass1"))).await;
    let tried = guesses.iter().filter(|answer| answer.status.as_u16() == 401).count();
    assert!(tried <= 10, "{tried} passwords were tried at once, the limit is 10");
}

#[sqlx::test(migrations = "./migrations")]
async fn requests_from_one_address_and_refreshes_of_one_session_are_limited(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    // Making the person refreshed once, so 59 are left.
    for _ in 0..59 {
        refresh(&site, &ana.secret).await.ok();
    }
    refresh(&site, &ana.secret).await.refused(429, "too_many");

    let window = std::time::Duration::from_secs(300);
    site.app.cache.count("ratelimit:auth_ip:127.0.0.1", 2999, window).await.unwrap();
    let ask = "/api/auth/username-available?username=someone";
    site.send(Method::GET, ask, None, None, None).await.ok();
    site.send(Method::GET, ask, None, None, None).await.refused(429, "too_many");
}

#[sqlx::test(migrations = "./migrations")]
async fn codes_are_few_and_end(db: PgPool) {
    let site = Site::with(db, |config| config.codes_per_day = 5).await;
    let ana = site.student("ana").await;
    send_code(&site, "who@binus.ac.id", "FORGOT_PASSWORD").await.refused(404, "email_not_found");
    for _ in 0..3 {
        send_code(&site, &ana.email, "FORGOT_PASSWORD").await.ok();
    }
    send_code(&site, &ana.email, "FORGOT_PASSWORD").await.refused(429, "too_many");
    let code = mailed_code(&site, &ana.email).await;
    assert_eq!(count(&site, "SELECT count(*) FROM verification_codes").await, 1, "a new code replaces the old");
    let stored: String = sqlx::query_scalar("SELECT code FROM verification_codes").fetch_one(site.db()).await.unwrap();
    assert!(!stored.contains(&code));
    sqlx::query("UPDATE verification_codes SET expires_at = now() - interval '1 second'")
        .execute(site.db())
        .await
        .unwrap();
    verify(&site, &ana.email, &code, "FORGOT_PASSWORD").await.refused(400, "code_expired");
    // A week later the job takes it.
    codes::delete_old(site.app.clone()).await.unwrap();
    assert_eq!(count(&site, "SELECT count(*) FROM verification_codes").await, 1);
    sqlx::query("UPDATE verification_codes SET expires_at = now() - interval '8 days'")
        .execute(site.db())
        .await
        .unwrap();
    codes::delete_old(site.app.clone()).await.unwrap();
    assert_eq!(count(&site, "SELECT count(*) FROM verification_codes").await, 0);

    // Three tries to verify in ten minutes, and one was used.
    for _ in 0..2 {
        verify(&site, &ana.email, "123456", "FORGOT_PASSWORD").await.refused(400, "code_expired");
    }
    verify(&site, &ana.email, "123456", "FORGOT_PASSWORD").await.refused(429, "too_many");

    // All codes of a day together: 3 are sent.
    for email in ["one@binus.ac.id", "two@binus.ac.id"] {
        send_code(&site, email, "REGISTER").await.ok();
    }
    send_code(&site, "three@binus.ac.id", "REGISTER").await.refused(429, "too_many");
}

#[sqlx::test(migrations = "./migrations")]
async fn five_wrong_codes_stop_the_guessing(db: PgPool) {
    let site = Site::new(db).await;
    let email = "guess@binus.ac.id";
    let code = proven(&site, email, "REGISTER").await;
    for _ in 0..5 {
        register(&site, email, "guesser", other_than(&code), ("", ""), false).await.refused(400, "wrong_code");
    }
    register(&site, email, "guesser", &code, ("", ""), false).await.refused(429, "too_many");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_forgotten_password_needs_the_code_and_signs_out_every_device(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let reset = |code: String, password: &'static str| {
        let body = json!({ "email": ana.email, "code": code, "new_password": password, "confirm_password": password });
        open(&site, "/api/auth/forgot-password", body)
    };
    send_code(&site, &ana.email, "FORGOT_PASSWORD").await.ok();
    let code = mailed_code(&site, &ana.email).await;
    reset(code.clone(), NEW_PASSWORD).await.refused(400, "code_not_verified");
    verify(&site, &ana.email, &code, "FORGOT_PASSWORD").await.ok();
    reset(String::new(), NEW_PASSWORD).await.refused(400, "wrong_code");
    reset(other_than(&code).into(), NEW_PASSWORD).await.refused(400, "wrong_code");
    reset(code.clone(), "short").await.refused(400, "password_too_short");
    reset(code.clone(), NEW_PASSWORD).await.ok();
    reset(code.clone(), "Third-pass-3").await.refused(400, "code_not_verified");
    site.get("/api/user-settings/me", &ana).await.refused(401, "signed_out");
    assert_eq!(refresh(&site, &ana.secret).await.ok()["access_token"], Value::Null);
    login(&site, &ana.email, PASSWORD).await.refused(401, "wrong_login");
    login(&site, &ana.email, NEW_PASSWORD).await.ok();
}

#[sqlx::test(migrations = "./migrations")]
async fn a_new_password_keeps_this_device_and_signs_out_the_others(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let other = login(&site, &ana.email, PASSWORD).await.ok()["access_token"].as_str().unwrap().to_owned();
    let body = json!({ "new_password": NEW_PASSWORD, "confirm_password": NEW_PASSWORD });
    site.put("/api/auth/change-password", &ana, body.clone()).await.refused(400, "code_not_verified");
    proven(&site, &ana.email, "CHANGE_PASSWORD").await;
    site.put("/api/auth/change-password", &ana, body).await.ok();
    site.get("/api/user-settings/me", &ana).await.ok();
    site.send(Method::GET, "/api/user-settings/me", Some(&other), None, None).await.refused(401, "signed_out");
    login(&site, &ana.email, NEW_PASSWORD).await.ok();
}

#[sqlx::test(migrations = "./migrations")]
async fn a_sign_in_is_told_once_for_each_device_and_five_times_a_day(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let from = |device: &'static str| {
        let request = Request::builder()
            .method(Method::POST)
            .uri("/api/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::USER_AGENT, device)
            .body(Body::from(json!({ "email": ana.email, "password": PASSWORD }).to_string()))
            .unwrap();
        site.ask(request)
    };
    from("<b>phone</b>").await.ok();
    from("<b>phone</b>").await.ok();
    let emails = site.emails().await;
    assert_eq!(emails.len(), 1);
    assert!(emails[0]["body"].as_str().unwrap().contains("&lt;b&gt;phone"), "the name of a device is not HTML");
    for device in ["two", "three", "four", "five", "six", "seven"] {
        from(device).await.ok();
    }
    assert_eq!(site.emails().await.len(), 5);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_leaving_account_is_hidden_at_once_and_a_login_keeps_it(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let post = site.write_post(&ana, "still here").await;
    site.follow(&bella, &ana).await;
    let start = |who: &Person, password: &str| {
        let token = who.token.clone();
        let body = json!({ "password": password });
        let site = &site;
        async move { site.send(Method::DELETE, "/api/auth/account", Some(&token), Some("any"), Some(body)).await }
    };
    start(&ana, "Wrong-pass1").await.refused(400, "wrong_password");
    let answer = start(&ana, PASSWORD).await;
    assert!(set_cookie(&answer).contains("Max-Age=0"));
    answer.ok();
    let days: i64 = sqlx::query_scalar(
        "SELECT round(extract(epoch FROM delete_after - now()) / 86400)::bigint FROM users WHERE user_id = $1",
    )
    .bind(ana.id)
    .fetch_one(site.db())
    .await
    .unwrap();
    assert_eq!(days, 30);
    site.get("/api/user-settings/me", &ana).await.refused(401, "signed_out");
    site.get(&format!("/api/profile/{}", ana.id), &bella).await.refused(404, "user_not_found");
    site.get(&format!("/api/threads/{post}"), &bella).await.refused(404, "post_not_found");
    let followers = site.get(&format!("/api/follows/{}/following", bella.id), &bella).await.ok();
    assert_eq!(followers["data"].as_array().unwrap().len(), 0);
    assert!(site.emails().await.iter().any(|mail| mail["subject"] == "Your Sunibgram account will be deleted"));

    leaving::delete_due(site.app.clone()).await.unwrap();
    assert_eq!(count(&site, "SELECT count(*) FROM users").await, 2, "not before its time");
    let back = login(&site, &ana.email, PASSWORD).await.ok();
    assert_eq!(back["kept"], true);
    assert_eq!(login(&site, &ana.email, PASSWORD).await.ok()["kept"], false);
    site.get(&format!("/api/threads/{post}"), &bella).await.ok();
    site.get(&format!("/api/profile/{}", ana.id), &bella).await.ok();
}

#[sqlx::test(migrations = "./migrations")]
async fn guessing_the_password_of_a_deletion_stops(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    for _ in 0..5 {
        let body = json!({ "password": "Wrong-pass1" });
        site.send(Method::DELETE, "/api/auth/account", Some(&ana.token), None, Some(body))
            .await
            .refused(400, "wrong_password");
    }
    let body = json!({ "password": PASSWORD });
    site.send(Method::DELETE, "/api/auth/account", Some(&ana.token), None, Some(body)).await.refused(429, "too_many");
}

#[sqlx::test(migrations = "./migrations")]
async fn the_last_admin_stays_also_when_two_leave_at_once(db: PgPool) {
    let site = Site::new(db).await;
    let one = site.admin("one").await;
    let body = json!({ "password": PASSWORD });
    let leave = |who: &Person| {
        let token = who.token.clone();
        let (site, body) = (&site, body.clone());
        async move { site.send(Method::DELETE, "/api/auth/account", Some(&token), Some("any"), Some(body)).await }
    };
    leave(&one).await.refused(400, "only_admin");
    let two = site.admin("two").await;
    let (first, second) = tokio::join!(leave(&one), leave(&two));
    assert_eq!([first, second].iter().filter(|answer| answer.status.is_success()).count(), 1);
    assert_eq!(count(&site, "SELECT count(*) FROM users WHERE delete_after IS NULL").await, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_closed_account_stays_hidden_until_an_admin_opens_it(db: PgPool) {
    let site = Site::new(db).await;
    let admin = site.admin("boss").await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let close = |user: i64, reason: &'static str| leaving::close(&site.app, admin.id, user, reason);
    assert!(close(ana.id, "  ").await.unwrap_err().is("reason_required"));
    assert!(leaving::close(&site.app, admin.id, ana.id, &"a".repeat(501)).await.unwrap_err().is("reason_too_long"));
    assert!(close(admin.id, "spam").await.is_err(), "an admin cannot be closed");
    assert!(close(999, "spam").await.unwrap_err().is("user_not_found"));
    assert!(leaving::reopen(&site.app, ana.id).await.unwrap_err().is("not_closed"));
    site.get("/api/user-settings/me", &ana).await.ok();

    close(ana.id, "spam").await.unwrap();
    site.get("/api/user-settings/me", &ana).await.refused(401, "signed_out");
    site.get(&format!("/api/profile/{}", ana.id), &bella).await.refused(404, "user_not_found");
    login(&site, &ana.email, PASSWORD).await.refused(403, "account_closed");
    login(&site, &ana.email, "Wrong-pass1").await.refused(401, "wrong_login");
    assert!(!session::open(&site.app, ana.id, "late").await.unwrap(), "a login that began before gets no session");
    assert!(!leaving::keep(&site.app, ana.id).await.unwrap(), "the owner cannot open it");
    send_code(&site, &ana.email, "REGISTER").await.refused(400, "email_taken");
    assert!(close(ana.id, "again").await.unwrap_err().is("cannot_close"));
    leaving::delete_due(site.app.clone()).await.unwrap();
    assert_eq!(count(&site, "SELECT count(*) FROM users").await, 3);
    assert!(site.emails().await.iter().any(|mail| mail["subject"] == "Your Sunibgram account is closed"));

    leaving::reopen(&site.app, ana.id).await.unwrap();
    login(&site, &ana.email, PASSWORD).await.ok();
    site.get(&format!("/api/profile/{}", ana.id), &bella).await.ok();
}

#[sqlx::test(migrations = "./migrations")]
async fn a_due_account_goes_with_everything_of_it_and_the_counts_of_others_go_down(db: PgPool) {
    let site = Site::new(db).await;
    let gone = site.student("gone").await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let picture = photo();
    let update = site.form(Method::PUT, "/api/profile/me", Some(&gone), &[], &[("avatar", "a.png", &picture)]).await;
    update.ok();
    let answer = site
        .form(Method::POST, "/api/threads", Some(&gone), &[("content", "mine")], &[("files", "p.png", &picture)])
        .await;
    let mine = post_id(&answer.ok());
    let theirs = post_id(
        &site
            .form(
                Method::POST,
                "/api/threads",
                Some(&ana),
                &[("content", "vote"), ("poll_options", "a"), ("poll_options", "b"), ("poll_duration_seconds", "3600")],
                &[],
            )
            .await
            .ok(),
    );
    let option: i64 =
        sqlx::query_scalar("SELECT min(option_id) FROM thread_poll_options").fetch_one(site.db()).await.unwrap();
    for who in [&gone, &bella] {
        for action in ["like", "bookmark", "repost"] {
            site.post(&format!("/api/threads/{theirs}/{action}"), who, Value::Null).await.ok();
        }
        site.post(&format!("/api/threads/{theirs}/poll/vote"), who, json!({ "option_id": option })).await.ok();
        site.form(
            Method::POST,
            "/api/threads",
            Some(who),
            &[("content", "re"), ("parent_id", &theirs.to_string())],
            &[],
        )
        .await
        .ok();
    }
    let answered = site
        .form(Method::POST, "/api/threads", Some(&ana), &[("content", "re"), ("parent_id", &mine.to_string())], &[])
        .await;
    let answered = post_id(&answered.ok());
    site.post(&format!("/api/threads/{mine}/repost"), &ana, Value::Null).await.ok();
    site.follow(&gone, &ana).await;
    site.follow(&ana, &gone).await;
    site.settled().await;
    // A community with others, one with nobody else, and a group of each kind.
    for sql in [
        "INSERT INTO communities (community_id, user_id, name, member_count) VALUES (1, $1, 'Shared', 3), (2, $1, 'Alone', 1)",
        "INSERT INTO community_members (community_id, user_id, role, joined_at, admin_since) VALUES
            (1, $1, 'ADMIN', now() - interval '9 days', now()), (1, $2, 'MEMBER', now() - interval '2 days', NULL),
            (1, $3, 'MEMBER', now() - interval '5 days', NULL), (2, $1, 'ADMIN', now(), now())",
        "INSERT INTO events (user_id, title, status, start_time, end_time, participant_count) VALUES
            ($2, 'Theirs', 'approved', now() + interval '9 days', now() + interval '10 days', 2),
            ($1, 'Mine', 'approved', now() + interval '9 days', now() + interval '10 days', 1)",
        "INSERT INTO event_participants (user_id, event_id) SELECT u, id FROM events, unnest(ARRAY[$1, $3]) u
            WHERE title = 'Theirs'",
        "INSERT INTO event_participants (user_id, event_id) SELECT $2, id FROM events WHERE title = 'Mine' AND $1 > 0",
        "INSERT INTO chat_rooms (room_id, type, name, member_count, encrypted_key) VALUES
            (1, 'group', 'Group', 3, 'k'), (2, 'group', 'Alone', 1, 'k')",
        "INSERT INTO chat_room_members (room_id, user_id) VALUES (1, $1), (1, $2), (1, $3), (2, $1)",
        "INSERT INTO chats (room_id, sender_id, message) VALUES (1, $1, 'x'), (1, $2, 'x')",
        "INSERT INTO verification_codes (email, code, type, expires_at)
            SELECT email, 'x', 'CHANGE_PASSWORD', now() FROM users WHERE user_id = $1",
    ] {
        let sql = sql
            .replace("$1", &gone.id.to_string())
            .replace("$2", &ana.id.to_string())
            .replace("$3", &bella.id.to_string());
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql)).execute(site.db()).await.unwrap();
    }

    let body = json!({ "password": PASSWORD });
    site.send(Method::DELETE, "/api/auth/account", Some(&gone.token), None, Some(body)).await.ok();
    site.settled().await;
    let told = count(&site, "SELECT count(*) FROM notifications WHERE type = 'event_cancelled'").await;
    assert_eq!(told, 1, "who joined is told that the event is cancelled");
    let heir: i64 = sqlx::query_scalar(
        "SELECT user_id FROM community_members WHERE community_id = 1 AND role = 'ADMIN' AND user_id <> $1",
    )
    .bind(gone.id)
    .fetch_one(site.db())
    .await
    .unwrap();
    assert_eq!(heir, bella.id, "the longest member gets the community");

    sqlx::query("UPDATE users SET delete_after = now() - interval '1 minute' WHERE user_id = $1")
        .bind(gone.id)
        .execute(site.db())
        .await
        .unwrap();
    assert!(!leaving::keep(&site.app, gone.id).await.unwrap(), "too late to come back");
    login(&site, &gone.email, PASSWORD).await.refused(401, "wrong_login");
    for _ in 0..2 {
        leaving::delete_due(site.app.clone()).await.unwrap();
    }

    let checks: [(&str, &str, i64); 23] = [
        ("accounts", "SELECT count(*) FROM users", 2),
        ("likes", "SELECT like_count::bigint FROM threads WHERE content = 'vote'", 1),
        ("saves", "SELECT bookmark_count::bigint FROM threads WHERE content = 'vote'", 1),
        ("reposts", "SELECT repost_count::bigint FROM threads WHERE content = 'vote'", 1),
        ("replies", "SELECT comment_count::bigint FROM threads WHERE content = 'vote'", 1),
        ("votes for the option", "SELECT sum(vote_count)::bigint FROM thread_poll_options", 1),
        ("votes of the poll", "SELECT total_votes::bigint FROM thread_polls", 1),
        ("followers", "SELECT sum(follower_count)::bigint FROM users", 0),
        ("following", "SELECT sum(following_count)::bigint FROM users", 0),
        ("members", "SELECT member_count::bigint FROM communities WHERE name = 'Shared'", 2),
        ("empty communities", "SELECT count(*) FROM communities WHERE name = 'Alone'", 0),
        ("events of the person", "SELECT count(*) FROM events WHERE title = 'Mine'", 0),
        ("going to other events", "SELECT participant_count::bigint FROM events", 1),
        ("people in the group", "SELECT member_count::bigint FROM chat_rooms WHERE name = 'Group'", 2),
        ("empty groups", "SELECT count(*) FROM chat_rooms WHERE name = 'Alone'", 0),
        ("messages", "SELECT count(*) FROM chats", 1),
        ("codes", "SELECT count(*) FROM verification_codes", 0),
        ("sessions", "SELECT count(*) FROM sessions", 2),
        ("posts of the person", "SELECT count(*) FROM threads WHERE content = 'mine'", 0),
        ("reposts of those posts", "SELECT count(*) FROM threads WHERE type = 'REPOST'", 1),
        ("likes rows", "SELECT count(*) FROM likes", 1),
        ("saved rows", "SELECT count(*) FROM bookmarks", 1),
        ("poll rows", "SELECT count(*) FROM thread_poll_votes", 1),
    ];
    let mut wrong = Vec::new();
    for (what, sql, want) in checks {
        let got: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql)).fetch_one(site.db()).await.unwrap();
        if got != want {
            wrong.push(format!("{what}: {got}, want {want}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
    let kept: i64 = sqlx::query_scalar("SELECT count(*) FROM threads WHERE thread_id = $1")
        .bind(answered)
        .fetch_one(site.db())
        .await
        .unwrap();
    assert_eq!(kept, 1, "answers by others stay");

    assert!(!site.stored.names().is_empty());
    files::delete_waiting(site.app.clone()).await.unwrap();
    assert!(site.stored.names().is_empty(), "{:?}", site.stored.names());
    assert_eq!(count(&site, "SELECT count(*) FROM deleted_files").await, 0);
    assert!(site.emails().await.iter().any(|mail| mail["subject"] == "Your Sunibgram account is deleted"));
    // The email and the username are free again.
    send_code(&site, &gone.email, "REGISTER").await.ok();
    let free = site.send(Method::GET, "/api/auth/username-available?username=gone", None, None, None).await.ok();
    assert_eq!(free["available"], true);
}
