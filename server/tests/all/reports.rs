use serde_json::{Value, json};
use sqlx::PgPool;

use crate::site::{Answer, Person, Site};

async fn violation(site: &Site, name: &str) -> String {
    let id: uuid::Uuid =
        sqlx::query_scalar("SELECT id FROM violations WHERE name = $1").bind(name).fetch_one(site.db()).await.unwrap();
    id.to_string()
}

async fn report(site: &Site, who: &Person, field: &str, about: i64, explanation: &str) -> Answer {
    let spam = violation(site, "Spam").await;
    let body = json!({ field: about, "violation_id": spam, "explanation": explanation });
    site.post("/api/reports", who, body).await
}

async fn list(site: &Site, admin: &Person, query: &str) -> Value {
    site.get(&format!("/api/reports{query}"), admin).await.ok()
}

fn explanations(list: &Value) -> Vec<String> {
    list["data"].as_array().unwrap().iter().map(|one| one["explanation"].as_str().unwrap().to_owned()).collect()
}

async fn status(site: &Site, admin: &Person, id: &str, status: &str) -> Answer {
    site.put(&format!("/api/reports/{id}/status"), admin, json!({ "status": status })).await
}

fn id_of(list: &Value, explanation: &str) -> String {
    let found = list["data"].as_array().unwrap().iter().find(|one| one["explanation"] == explanation);
    found.unwrap()["id"].as_str().unwrap().to_owned()
}

#[sqlx::test(migrations = "./migrations")]
async fn a_report_is_saved_once_while_it_is_open(db: PgPool) {
    let site = Site::new(db).await;
    let (admin, author, one, two) =
        (site.admin("boss").await, site.student("author").await, site.student("one").await, site.student("two").await);
    let post = site.write_post(&author, "buy my thing").await;

    report(&site, &one, "reported_user_id", one.id, "").await.refused(400, "report_self");
    report(&site, &one, "reported_user_id", 999_999_999, "").await.refused(404, "user_not_found");
    report(&site, &one, "reported_post_id", 999_999_999, "").await.refused(404, "post_not_found");
    let spam = violation(&site, "Spam").await;
    site.post("/api/reports", &one, json!({ "violation_id": spam })).await.refused(400, "bad_request");
    let unknown = json!({ "reported_post_id": post, "violation_id": "00000000-0000-4000-8000-000000000000" });
    site.post("/api/reports", &one, unknown).await.refused(404, "violation_not_found");

    let (a, b) = tokio::join!(
        report(&site, &one, "reported_post_id", post, "first"),
        report(&site, &one, "reported_post_id", post, "first")
    );
    a.ok();
    b.ok();
    report(&site, &one, "reported_user_id", author.id, "person").await.ok();
    report(&site, &one, "reported_user_id", author.id, "person again").await.ok();
    report(&site, &two, "reported_post_id", post, "second").await.ok();
    assert_eq!(list(&site, &admin, "").await["meta"]["total"], 3);
    site.delete(&format!("/api/violations/{spam}"), &admin).await.refused(400, "still_in_use");

    let first = id_of(&list(&site, &admin, "").await, "first");
    let shown = site.get(&format!("/api/reports/{first}"), &admin).await.ok();
    assert_eq!((&shown["other_reports"], &shown["same_post"]), (&json!(2), &json!(1)));
    assert_eq!(
        (&shown["about"], &shown["text"], &shown["post"]["id"]),
        (&json!("post"), &json!("buy my thing"), &json!(post))
    );
    assert_eq!(shown["person"]["user_id"], author.id);
    assert_eq!(shown["reporter"]["username"], "one");

    // Closed, then reported again: the old one cannot open beside the new one.
    status(&site, &admin, &first, "rejected").await.ok();
    status(&site, &admin, &first, "resolved").await.refused(400, "report_answered");
    status(&site, &admin, &first, "done").await.refused(400, "bad_request");
    report(&site, &one, "reported_post_id", post, "new").await.ok();
    status(&site, &admin, &first, "pending").await.refused(400, "report_open");
    let newer = id_of(&list(&site, &admin, "").await, "new");
    status(&site, &admin, &newer, "resolved").await.ok();
    status(&site, &admin, &first, "pending").await.ok();
    let open = site.get(&format!("/api/reports/{first}"), &admin).await.ok();
    assert!(open.get("closed_by").is_none() && open.get("closed_at").is_none(), "{open}");
    let closed = site.get(&format!("/api/reports/{newer}"), &admin).await.ok();
    assert_eq!(closed["closed_by"], "boss");
    status(&site, &admin, "00000000-0000-4000-8000-000000000000", "resolved").await.refused(404, "report_not_found");
}

#[sqlx::test(migrations = "./migrations")]
async fn open_reports_come_first_from_the_oldest(db: PgPool) {
    let site = Site::new(db).await;
    let (admin, author, reporter) =
        (site.admin("boss").await, site.student("author").await, site.student("reporter").await);
    for (name, age) in [("a", 4), ("b", 3), ("c", 2), ("d", 1)] {
        let post = site.write_post(&author, &format!("post {name}")).await;
        report(&site, &reporter, "reported_post_id", post, name).await.ok();
        site.run(&format!(
            "UPDATE reports SET created_at = now() - interval '{age} days' WHERE explanation = '{name}'"
        ))
        .await;
    }
    let all = list(&site, &admin, "").await;
    for name in ["a", "b"] {
        status(&site, &admin, &id_of(&all, name), "resolved").await.ok();
    }

    assert_eq!(explanations(&list(&site, &admin, "").await), ["c", "d", "b", "a"]);
    assert_eq!(explanations(&list(&site, &admin, "?status=resolved").await), ["b", "a"]);
    let page = list(&site, &admin, "?limit=3&page=2").await;
    assert_eq!((explanations(&page), &page["meta"]["total"]), (vec!["a".to_owned()], &json!(4)));
    assert_eq!(explanations(&list(&site, &admin, "?q=post%20c").await), ["c"]);
    for words in ["author", "reporter", "spam"] {
        assert_eq!(list(&site, &admin, &format!("?q={words}")).await["meta"]["total"], 4, "{words}");
    }
    assert_eq!(list(&site, &admin, "?q=%25").await["meta"]["total"], 0);
    site.get("/api/reports?status=done", &admin).await.refused(400, "bad_request");
}

#[sqlx::test(migrations = "./migrations")]
async fn removing_a_post_closes_every_report_about_it_and_tells_the_author_once(db: PgPool) {
    let site = Site::new(db).await;
    let (admin, author, one, two) =
        (site.admin("boss").await, site.student("author").await, site.student("one").await, site.student("two").await);
    let post = site.write_post(&author, "rude words").await;
    let other = site.write_post(&author, "fine").await;
    report(&site, &one, "reported_post_id", post, "one").await.ok();
    report(&site, &two, "reported_post_id", post, "two").await.ok();
    report(&site, &one, "reported_post_id", other, "other").await.ok();
    let all = list(&site, &admin, "").await;
    let at = format!("/api/reports/{}/post", id_of(&all, "one"));

    let (a, b) = tokio::join!(site.delete(&at, &admin), site.delete(&at, &admin));
    assert!(a.status.is_success() || b.status.is_success(), "{} and {}", a.body, b.body);
    site.settled().await;
    assert!(!site.get(&format!("/api/threads/{post}"), &author).await.status.is_success());
    let resolved = list(&site, &admin, "?status=resolved").await;
    assert_eq!(resolved["meta"]["total"], 2);
    assert_eq!(resolved["data"][0]["text"], "rude words", "a report keeps what it was about");
    assert_eq!(explanations(&list(&site, &admin, "?status=pending").await), ["other"]);
    let told = "SELECT count(*) FROM notifications WHERE type = 'post_removed'";
    assert_eq!(site.number(told).await, 1);
    site.delete(&at, &admin).await.refused(400, "report_answered");

    // A report about a person has no post to remove.
    report(&site, &one, "reported_user_id", author.id, "person").await.ok();
    let person = id_of(&list(&site, &admin, "").await, "person");
    site.delete(&format!("/api/reports/{person}/post"), &admin).await.refused(404, "post_not_found");
}
