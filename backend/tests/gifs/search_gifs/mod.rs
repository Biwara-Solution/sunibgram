use crate::support::Site;
use axum::{Json, Router, extract::Request};
use serde_json::json;
use sqlx::PgPool;
use std::sync::{Arc, Mutex};

type Asked = Arc<Mutex<Vec<String>>>;

/// Answers in place of KLIPY, and refuses the words "used up" as KLIPY does.
async fn klipy(asked: Asked) -> String {
    let answer = async move |request: Request| {
        let address = request.uri().to_string();
        let refuses = address.contains("used");
        asked.lock().unwrap().push(address);
        Json(if refuses {
            json!({ "result": false })
        } else {
            json!({ "result": true, "data": { "data": [{ "slug": "cat" }], "current_page": 1, "has_next": true } })
        })
    };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, Router::new().fallback(answer)).await });
    address
}

#[sqlx::test(migrations = "./migrations")]
async fn the_server_asks_klipy(db: PgPool) {
    let asked = Asked::default();
    let url = klipy(asked.clone()).await;
    let site = Site::with(db, |config| {
        config.gifs.url = url;
        config.gifs.key = "secret-key".into();
    })
    .await;
    let one = site.student("one").await;

    let found = site.get("/api/gifs?q=%20Funny%20Cat%26page%3D9", &one).await.ok();
    assert_eq!(found, json!({ "data": [{ "slug": "cat" }], "has_next": true }));
    site.get("/api/gifs?page=2", &one).await.ok();
    assert_eq!(
        *asked.lock().unwrap(),
        [
            "/secret-key/gifs/search?per_page=24&page=1&q=Funny+Cat%26page%3D9",
            "/secret-key/gifs/trending?per_page=24&page=2",
        ]
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn a_refusal_shows_no_key(db: PgPool) {
    let url = klipy(Asked::default()).await;
    let site = Site::with(db, |config| {
        config.gifs.url = url;
        config.gifs.key = "secret-key".into();
    })
    .await;
    let one = site.student("one").await;

    let answer = site.get("/api/gifs?q=used%20up", &one).await;
    assert!(!answer.body.to_string().contains("secret-key"));
    answer.refused(503, "try_again");
    site.get("/api/gifs?page=0", &one).await.refused(400, "bad_request");
    site.get(&format!("/api/gifs?q={}", "a".repeat(101)), &one).await.refused(400, "bad_request");
}

#[sqlx::test(migrations = "./migrations")]
async fn one_person_cannot_use_up_the_key(db: PgPool) {
    let url = klipy(Asked::default()).await;
    let site = Site::with(db, |config| {
        config.gifs.url = url;
        config.gifs.key = "secret-key".into();
    })
    .await;
    let (one, two) = (site.student("one").await, site.student("two").await);

    for number in 0..30 {
        site.get(&format!("/api/gifs?q={number}"), &one).await.ok();
    }
    site.get("/api/gifs?q=more", &one).await.refused(429, "too_many");
    site.get("/api/gifs?q=more", &two).await.ok();
}

#[sqlx::test(migrations = "./migrations")]
async fn without_a_key_there_are_no_gifs(db: PgPool) {
    let site = Site::new(db).await;
    let one = site.student("one").await;
    site.get("/api/gifs", &one).await.refused(503, "try_again");
}
