use super::*;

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
