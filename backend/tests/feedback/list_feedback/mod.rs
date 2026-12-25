use super::*;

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
