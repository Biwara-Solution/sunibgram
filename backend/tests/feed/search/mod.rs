use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_search_takes_the_words_as_they_are_and_narrows(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let percent = site.write_post(&ana, "50% off").await;
    let fifty = site.write_post(&bella, "500 OFF").await;
    for path in ["/api/explore/latest", "/api/explore/top?q=%20"] {
        site.get(path, &ana).await.refused(400, "query_required");
    }
    assert_eq!(list(&site, &ana, "/api/explore/latest?q=50%25").await, [percent]);
    assert_eq!(list(&site, &ana, "/api/explore/latest?q=_").await, Vec::<i64>::new());
    assert_eq!(list(&site, &ana, "/api/explore/latest?q=off").await, [fifty, percent]);
    assert_eq!(list(&site, &ana, "/api/explore/latest?q=off&from=@BELLA").await, [fifty]);
    run(&site, &format!("UPDATE threads SET created_at = now() - interval '3 days' WHERE thread_id = {fifty}")).await;
    assert_eq!(list(&site, &ana, "/api/explore/latest?q=off&days=2").await, [percent]);
    run(&site, &format!("UPDATE users SET faculty_id = 2 WHERE user_id = {}", bella.id)).await;
    assert_eq!(list(&site, &ana, "/api/explore/latest?q=off&faculty=2").await, [fifty]);
    // Top is by reactions, not by time.
    act(&site, &bella, fifty, "like").await.ok();
    assert_eq!(list(&site, &ana, "/api/explore/top?q=of").await, [fifty, percent]);
}
