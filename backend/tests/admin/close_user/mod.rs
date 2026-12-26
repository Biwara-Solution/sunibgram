use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn an_admin_finds_closes_and_opens_an_account(db: PgPool) {
    let site = Site::new(db).await;
    let admin = site.admin("boss").await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let post = site.write_post(&ana, "hello").await;
    let found = site.get("/api/admin/users?q=ana@", &admin).await.ok();
    assert_eq!(ids(&found["data"], "user_id"), [ana.id]);
    let one = format!("/api/admin/users/{}", ana.id);
    let shown = site.get(&one, &admin).await.ok();
    assert_eq!((&shown["post_count"], shown.get("closed_at")), (&json!(1), None));

    site.post(&format!("{one}/close"), &admin, json!({ "reason": "" })).await.refused(400, "reason_required");
    site.post(&format!("{one}/close"), &admin, json!({ "reason": "spam" })).await.ok();
    assert_eq!(site.get(&one, &admin).await.ok()["closed_reason"], "spam");
    site.get("/api/threads", &ana).await.refused(401, "signed_out");
    site.get(&format!("/api/threads/{post}"), &bella).await.refused(404, "post_not_found");
    site.post(&format!("{one}/close"), &admin, json!({ "reason": "again" })).await.refused(400, "cannot_close");

    site.post(&format!("{one}/reopen"), &admin, json!({})).await.ok();
    site.post(&format!("{one}/reopen"), &admin, json!({})).await.refused(400, "not_closed");
    assert!(site.get(&one, &admin).await.ok().get("closed_reason").is_none());
    site.get(&format!("/api/threads/{post}"), &bella).await.ok();
}
