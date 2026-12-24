use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_new_student_follows_five_people_or_everyone_first(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let _admin = site.admin("boss").await;
    let bella = site.student("bella").await;
    let caca = site.student("caca").await;
    sqlx::query("UPDATE users SET onboarding_completed = false WHERE user_id = $1")
        .bind(ana.id)
        .execute(site.db())
        .await
        .unwrap();
    private(&site, &caca, true).await;
    let status = site.get("/api/profile/me/onboarding/status", &ana).await.ok();
    assert_eq!(status["required_follows"], 2, "admins do not count");
    let done = "/api/profile/me/onboarding/complete";
    site.follow(&ana, &bella).await;
    site.post(done, &ana, Value::Null).await.refused(400, "follow_more");
    follow(&site, &ana, &caca).await.ok();
    site.post(done, &ana, Value::Null).await.ok();
    assert_eq!(site.get("/api/profile/me", &ana).await.ok()["onboarding_completed"], true);
    for name in ["d1", "d22", "e33", "f44"] {
        site.student(name).await;
    }
    let status = site.get("/api/profile/me/onboarding/status", &bella).await.ok();
    assert_eq!(status["required_follows"], 5);
}
