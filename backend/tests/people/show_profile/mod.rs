use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn only_the_owner_reads_the_private_parts_of_a_profile(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let friend = site.student("friend").await;
    change(&site, &ana, &[("bio", "hello\r\nthere"), ("birthday_date", "2000-01-02")], &[]).await.ok();
    site.follow(&bella, &friend).await;
    site.follow(&friend, &ana).await;
    let own = site.get("/api/profile/me", &ana).await.ok();
    assert_eq!(own["email"], "ana@binus.ac.id");
    assert_eq!(own["birthday_date"], "2000-01-02");
    assert_eq!(own["bio"], "hello\nthere");
    let seen = profile(&site, &bella, &ana).await.ok();
    for field in ["email", "birthday_date", "gender"] {
        assert_eq!(seen[field], "", "{field}");
    }
    assert_eq!(seen["followed_by"], json!(["friend"]));
    assert!(seen.get("username_change_available_at").is_none());
    profile(&site, &bella, &bella).await.ok();
    site.get("/api/profile/999", &ana).await.refused(404, "user_not_found");
}
