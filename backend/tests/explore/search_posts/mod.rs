use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_search_of_posts_needs_words(db: PgPool) {
    let site = Site::new(db).await;
    let (viewer, author) = (site.student("viewer").await, site.student("author").await);
    let plain = site.write_post(&author, "a 100% sure thing").await;
    let other = site.write_post(&viewer, "100 things").await;
    for path in ["/api/explore/top", "/api/explore/latest"] {
        site.get(&format!("{path}?q=%20"), &viewer).await.refused(400, "query_required");
        assert_eq!(ids(&site.get(&format!("{path}?q=100%25"), &viewer).await.ok()["data"], "id"), [plain]);
    }
    let latest = site.get("/api/explore/latest?q=thing", &viewer).await.ok();
    assert_eq!(ids(&latest["data"], "id"), [other, plain]);
    let from = site.get("/api/explore/latest?q=thing&from=%40author", &viewer).await.ok();
    assert_eq!(ids(&from["data"], "id"), [plain]);
    site.block(&author, &viewer).await;
    assert_eq!(ids(&site.get("/api/explore/latest?q=thing", &viewer).await.ok()["data"], "id"), [other]);
}
