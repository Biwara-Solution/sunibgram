use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn settings_belong_to_one_person(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let usual = site.get("/api/user-settings/me", &ana).await.ok();
    assert_eq!(
        usual,
        json!({ "user_id": ana.id, "is_private": false, "user_theme": "system",
            "like_notices": true, "archive_after_days": 0 })
    );
    site.put("/api/user-settings/me/theme", &ana, json!({ "user_theme": "BLACK" })).await.ok();
    site.put("/api/user-settings/me/theme", &ana, json!({ "user_theme": "blue" })).await.refused(400, "bad_request");
    site.put("/api/user-settings/me/like-notices", &ana, json!({ "on": false })).await.ok();
    let now = site.get("/api/user-settings/me", &ana).await.ok();
    assert_eq!((&now["user_theme"], &now["like_notices"]), (&json!("black"), &json!(false)));
    assert_eq!(site.get("/api/user-settings/me", &bella).await.ok()["user_theme"], "system");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_public_account_accepts_everyone_who_waited(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    private(&site, &ana, true).await;
    let mut fans = Vec::new();
    for name in ["one", "two", "three"] {
        let fan = site.student(name).await;
        follow(&site, &fan, &ana).await.ok();
        fans.push(fan);
    }
    assert_eq!((waiting(&site, &ana).await, followers(&site, &ana).await), (3, 0));
    private(&site, &ana, false).await;
    assert_eq!((waiting(&site, &ana).await, followers(&site, &ana).await), (0, 3));
    for fan in &fans {
        assert_eq!(following(&site, fan).await, 1);
    }
    site.settled().await;
    let told =
        site.number("SELECT count(DISTINCT recipient_user_id) FROM notifications WHERE type = 'follow_accepted'");
    assert_eq!(told.await, 3);
    private(&site, &ana, false).await;
    assert_eq!(followers(&site, &ana).await, 3);
}
