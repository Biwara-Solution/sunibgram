use super::*;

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
