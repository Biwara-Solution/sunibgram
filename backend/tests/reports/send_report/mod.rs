use super::*;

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
