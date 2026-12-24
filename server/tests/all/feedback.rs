use axum::http::Method;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::site::{Answer, Person, Site, photo};

async fn send(site: &Site, who: &Person, kind: &str, body: &str, files: &[(&str, &str, &[u8])]) -> Answer {
    site.form(Method::POST, "/api/feedback", Some(who), &[("type", kind), ("body", body)], files).await
}

fn bodies(list: &Value) -> Vec<String> {
    list["data"].as_array().unwrap().iter().map(|one| one["body"].as_str().unwrap().to_owned()).collect()
}

#[sqlx::test(migrations = "./migrations")]
async fn feedback_keeps_at_most_four_photos(db: PgPool) {
    let site = Site::new(db).await;
    let (admin, who) = (site.admin("boss").await, site.student("who").await);
    let picture = photo();
    let photos: Vec<(&str, &str, &[u8])> = (0..5).map(|_| ("files", "a.png", picture.as_slice())).collect();

    send(&site, &who, "bug", "too many", &photos).await.refused(422, "too_many_files");
    send(&site, &who, "praise", "x", &photos[..1]).await.refused(400, "bad_request");
    send(&site, &who, "bug", " ", &photos[..1]).await.refused(400, "body_required");
    send(&site, &who, "bug", &"a".repeat(5001), &photos[..1]).await.refused(400, "body_too_long");
    let mixed: [(&str, &str, &[u8]); 2] = [("files", "a.png", &picture), ("files", "b.png", b"not a photo")];
    assert!(!send(&site, &who, "bug", "x", &mixed).await.status.is_success());
    assert!(site.stored.names().is_empty(), "{:?}", site.stored.names());

    send(&site, &who, "bug", " it broke ", &photos[..4]).await.ok();
    let list = site.get("/api/feedback", &admin).await.ok();
    assert_eq!(bodies(&list), ["it broke"]);
    assert_eq!(list["data"][0]["images"].as_array().unwrap().len(), 4);
    assert_eq!(list["data"][0]["author"], json!({ "user_id": who.id, "username": "who" }));
}

#[sqlx::test(migrations = "./migrations")]
async fn open_feedback_comes_first_and_the_list_is_narrowed(db: PgPool) {
    let site = Site::new(db).await;
    let (admin, who) = (site.admin("boss").await, site.student("who").await);
    for (kind, body, age) in [("bug", "a", 4), ("feature_request", "b", 3), ("bug", "c", 2), ("bug", "d", 1)] {
        send(&site, &who, kind, body, &[]).await.ok();
        site.run(&format!("UPDATE feedbacks SET created_at = now() - interval '{age} days' WHERE body = '{body}'"))
            .await;
    }
    let get = async |query: &str| site.get(&format!("/api/feedback{query}"), &admin).await.ok();
    let all = get("").await;
    let status = |id: &Value, status: &str| {
        let path = format!("/api/feedback/{}/status", id.as_str().unwrap());
        let body = json!({ "status": status });
        let (site, admin) = (&site, &admin);
        async move { site.patch(&path, admin, body).await }
    };
    for index in [0, 1] {
        status(&all["data"][index]["id"], "resolved").await.ok();
    }

    assert_eq!(bodies(&get("").await), ["c", "d", "b", "a"]);
    assert_eq!(bodies(&get("?type=feature_request").await), ["b"]);
    assert_eq!(bodies(&get("?status=open").await), ["c", "d"]);
    assert_eq!(bodies(&get("?q=c").await), ["c"]);
    assert_eq!(get("?q=WHO").await["meta"]["total"], 4);
    let page = get("?limit=3&page=2").await;
    assert_eq!((bodies(&page), &page["meta"]["total"]), (vec!["a".to_owned()], &json!(4)));
    site.get("/api/feedback?status=done", &admin).await.refused(400, "bad_request");
    site.get("/api/feedback?type=praise", &admin).await.refused(400, "bad_request");
    status(&all["data"][0]["id"], "done").await.refused(400, "bad_request");
    status(&json!("00000000-0000-4000-8000-000000000000"), "open").await.refused(404, "feedback_not_found");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_browser_reports_twenty_crashes_an_hour(db: PgPool) {
    let site = Site::new(db).await;
    let (who, other) = (site.student("who").await, site.student("other").await);
    let crash = json!({ "message": "boom", "stack": "at x", "page": "/home" });

    let empty = json!({ "message": "" });
    site.post("/api/feedback/crash", &who, empty).await.refused(400, "bad_request");
    let long = json!({ "message": "boom", "stack": "a".repeat(4001) });
    site.post("/api/feedback/crash", &who, long).await.refused(400, "bad_request");
    for _ in 0..20 {
        site.post("/api/feedback/crash", &who, crash.clone()).await.ok();
    }
    let answer = site.post("/api/feedback/crash", &who, crash.clone()).await;
    assert_eq!(answer.status.as_u16(), 429, "{}", answer.body);
    site.post("/api/feedback/crash", &other, crash).await.ok();
}
