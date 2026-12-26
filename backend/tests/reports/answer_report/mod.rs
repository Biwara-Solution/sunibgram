use super::*;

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
