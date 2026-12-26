use super::*;
use crate::support::RedisSwitch;
use axum::{Router, middleware::from_fn_with_state, routing::get};
use sqlx::{
    ConnectOptions,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use std::sync::Arc;
use sunibgram::platform::{db, http::Places};
use tokio::sync::Notify;
use tower::ServiceExt;

#[sqlx::test(migrations = "./migrations")]
async fn a_body_without_a_length_or_too_large_is_refused(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let request = |kind: &str, size: u64, chunked: bool| {
        let mut request = Request::builder()
            .method(Method::POST)
            .uri("/api/threads")
            .header(header::ORIGIN, ORIGIN)
            .header(header::AUTHORIZATION, format!("Bearer {}", ana.token))
            .header(header::CONTENT_TYPE, kind);
        request = if chunked {
            request.header(header::TRANSFER_ENCODING, "chunked")
        } else {
            request.header(header::CONTENT_LENGTH, size)
        };
        site.ask(request.body(Body::empty()).unwrap())
    };
    let form = "multipart/form-data; boundary=x";
    request(form, 0, true).await.refused(411, "length_required");
    request(form, (25 << 20) + 1, false).await.refused(413, "file_too_large");
    request("application/json", (1 << 20) + 1, false).await.refused(413, "file_too_large");

    // A gibibyte of uploads a day for each person.
    let day = Duration::from_secs(24 * 60 * 60);
    let key = format!("ratelimit:user_upload:{}", ana.id);
    site.app.cache.count(&key, 1 << 30, day).await.unwrap();
    let picture = crate::support::photo();
    let form = site.form(Method::POST, "/api/threads", Some(&ana), &[], &[("files", "a.png", &picture)]).await;
    form.refused(429, "too_many");
    request("Multipart/Form-Data; boundary=x", 1 << 20, false).await.refused(429, "too_many");
    assert!(site.stored.names().is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn a_person_makes_240_changes_a_minute_and_reads_without_end(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let key = format!("ratelimit:user_write:{}", ana.id);
    let used: i64 = site.app.cache.count(&key, 0, Duration::from_secs(60)).await.unwrap().0;
    site.app.cache.count(&key, 239 - used, Duration::from_secs(60)).await.unwrap();
    let theme = json!({ "user_theme": "black" });
    site.put("/api/user-settings/me/theme", &ana, theme.clone()).await.ok();
    site.put("/api/user-settings/me/theme", &ana, theme).await.refused(429, "too_many");
    site.get("/api/user-settings/me", &ana).await.ok();
}

#[tokio::test]
async fn a_full_server_refuses_at_once_and_recovers() {
    let gate = Arc::new(Notify::new());
    let wait = gate.clone();
    let work = async move || wait.notified().await;
    let router = Router::new()
        .route("/", get(work.clone()).post(async || "sent"))
        .layer(from_fn_with_state(Places::new(2), Places::take));
    let ask = |method: Method, body: &'static str| {
        let request = Request::builder().method(method).uri("/").header(header::CONTENT_LENGTH, body.len());
        router.clone().oneshot(request.body(Body::from(body)).unwrap())
    };
    let first = tokio::spawn(ask(Method::GET, ""));
    let gone = tokio::spawn(ask(Method::GET, ""));
    tokio::time::sleep(Duration::from_millis(50)).await;
    let refused = ask(Method::GET, "").await.unwrap();
    assert_eq!((refused.status().as_u16(), refused.headers()[header::RETRY_AFTER].to_str().unwrap()), (503, "1"));
    assert_eq!(ask(Method::POST, "a new post").await.unwrap().status(), 200, "a request with a body gets in");

    gone.abort();
    assert!(gone.await.unwrap_err().is_cancelled());
    let next = tokio::spawn(ask(Method::GET, ""));
    tokio::time::sleep(Duration::from_millis(50)).await;
    gate.notify_waiters();
    assert_eq!(first.await.unwrap().unwrap().status(), 200);
    assert_eq!(next.await.unwrap().unwrap().status(), 200, "the place of someone who left is free");
}

#[sqlx::test(migrations = "./migrations")]
async fn without_a_free_connection_people_are_asked_to_try_again(options: PgPoolOptions, connect: PgConnectOptions) {
    let pool = options.max_connections(1).acquire_timeout(Duration::from_millis(300)).connect_with(connect).await;
    let site = Site::new(pool.unwrap()).await;
    let ana = site.student("ana").await;
    let _taken = site.db().acquire().await.unwrap();
    let answer = site.get("/api/bookmarks", &ana).await;
    assert_eq!(answer.headers[header::RETRY_AFTER], "1");
    assert_eq!(answer.headers[header::CACHE_CONTROL], "no-store");
    answer.refused(503, "try_again");
}

#[sqlx::test(migrations = "./migrations")]
async fn only_our_proxy_says_where_a_visitor_comes_from(db: PgPool) {
    // Every request of a test comes from 127.0.0.1.
    let login = async |site: &Site, forwarded: &str| {
        let request = Request::builder()
            .method(Method::POST)
            .uri("/api/auth/login")
            .header(header::ORIGIN, ORIGIN)
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-forwarded-for", forwarded)
            .body(Body::from(json!({ "email": "no@binus.ac.id", "password": "x" }).to_string()));
        site.ask(request.unwrap()).await.status.as_u16()
    };
    let refused_after = async |site: &Site, address: &str| {
        for turn in 0..200 {
            if login(site, address).await == 429 {
                return turn;
            }
        }
        panic!("one address signs in without end");
    };
    let open = Site::new(db.clone()).await;
    refused_after(&open, "10.0.0.1").await;
    assert_eq!(login(&open, "10.0.0.2").await, 429, "a visitor cannot make up an address");

    let behind = Site::with(db, |config| config.trusted_proxies = vec!["127.0.0.1/32".parse().unwrap()]).await;
    refused_after(&behind, "10.0.0.1").await;
    assert_eq!(login(&behind, "9.9.9.9, 10.0.0.1").await, 429, "only the last address is from the proxy");
}

#[sqlx::test(migrations = "./migrations")]
async fn health_says_what_is_down(db: PgPool) {
    let switch = RedisSwitch::new().await;
    let site = Site::with(db.clone(), |config| {
        let number = config.redis_addr.split_once('/').unwrap().1;
        config.redis_addr = format!("127.0.0.1:{}/{number}", switch.port);
    })
    .await;
    let health = async || {
        let answer = site.ask(Request::builder().uri("/health").body(Body::empty()).unwrap()).await;
        (answer.status.as_u16(), answer.body)
    };
    let up = json!({ "database": "up", "cache": "up", "jobs": "up", "email": "up", "errors": "up" });
    assert_eq!(health().await, (200, up));
    let since = Utc::now() - TimeDelta::minutes(6);
    site.app.cache.set("email:failing", &since, Duration::from_secs(60)).await.unwrap();
    let (status, state) = health().await;
    assert_eq!((status, &state["email"]), (200, &json!("late")), "the mailbox refuses everything");
    switch.off();
    let (status, state) = health().await;
    assert_eq!((status, &state["database"], &state["cache"]), (200, &json!("up"), &json!("down")), "still works");
    switch.on();
    db.close().await;
    let (status, state) = health().await;
    assert_eq!((status, &state["database"]), (503, &json!("down")));
}

#[sqlx::test(migrations = "./migrations")]
async fn a_character_that_cannot_be_saved_is_refused(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    site.get("/api/explore/people?q=%00", &ana).await.refused(400, "bad_request");
    site.put("/api/feeds/order", &ana, json!({ "order": ["a\u{0}"] })).await.refused(400, "bad_request");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_restart_of_the_database_costs_one_request_at_most(_: PgPoolOptions, connect: PgConnectOptions) {
    let site = Site::new(db::pool(connect.clone(), 5)).await;
    let ana = site.student("ana").await;
    let used: Vec<_> = futures_util::future::join_all((0..5).map(|_| site.db().acquire())).await;
    drop(used);
    let mut admin = connect.connect().await.unwrap();
    sqlx::query(
        "SELECT pg_terminate_backend(pid) FROM pg_stat_activity
        WHERE datname = current_database() AND pid <> pg_backend_pid()",
    )
    .execute(&mut admin)
    .await
    .unwrap();
    let mut answers = Vec::new();
    for _ in 0..6 {
        answers.push(site.get("/api/bookmarks", &ana).await.status.as_u16());
    }
    assert!(matches!(answers[0], 200 | 503), "{answers:?}");
    assert_eq!(answers[1..], [200; 5], "{answers:?}");
}
