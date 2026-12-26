use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn names_and_campus_change_only_now_and_then(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    change(&site, &ana, &[("username", "BELLA")], &[]).await.refused(400, "username_taken");
    change(&site, &ana, &[("username", "a b")], &[]).await.refused(400, "username_letters");
    change(&site, &ana, &[("name", "Ana Putri"), ("username", "ana_p"), ("faculty_location_id", "2")], &[]).await.ok();
    let own = site.get("/api/profile/me", &ana).await.ok();
    for field in ["name_change_available_at", "username_change_available_at", "faculty_location_change_available_at"] {
        assert!(own[field].is_string(), "{field}");
    }
    change(&site, &ana, &[("name", "Ana Again")], &[]).await.refused(400, "name_wait");
    change(&site, &ana, &[("username", "ana_again")], &[]).await.refused(400, "username_wait");
    change(&site, &ana, &[("faculty_location_id", "3")], &[]).await.refused(400, "campus_wait");
    // The same values are no change.
    change(&site, &ana, &[("name", "Ana Putri"), ("username", "ana_p"), ("faculty_location_id", "2")], &[]).await.ok();
    let history = site.get(&format!("/api/profile/{}/username-history", ana.id), &bella).await.ok();
    assert_eq!(history["count"], 1);
    assert_eq!(history["changes"][0]["old_username"], "ana");
    assert_eq!(history["changes"][0]["new_username"], "ana_p");

    sqlx::query("UPDATE profile_field_changes SET changed_at = now() - interval '8 days'")
        .execute(site.db())
        .await
        .unwrap();
    change(&site, &ana, &[("name", "Ana Again"), ("username", "ana_again")], &[]).await.ok();
    change(&site, &ana, &[("faculty_location_id", "3")], &[]).await.refused(400, "campus_wait");
    let history = site.get(&format!("/api/profile/{}/username-history", ana.id), &ana).await.ok();
    assert_eq!(history["changes"][0]["new_username"], "ana_again", "newest first");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_change_that_fails_saves_nothing_and_keeps_no_file(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let _bella = site.student("bella").await;
    let picture = photo();
    let avatar: &[(&str, &str, &[u8])] = &[("avatar", "a.png", &picture)];
    change(&site, &ana, &[("username", "bella"), ("bio", "new")], avatar).await.refused(400, "username_taken");
    change(&site, &ana, &[("clear_avatar", "true")], avatar).await.refused(400, "bad_request");
    change(&site, &ana, &[("bio", &"a".repeat(161))], avatar).await.refused(400, "bio_too_long");
    change(&site, &ana, &[], &[("avatar", "b.png", b"<html>")]).await.refused(400, "image_type");
    assert!(site.stored.names().is_empty(), "{:?}", site.stored.names());
    assert_eq!(site.get("/api/profile/me", &ana).await.ok()["bio"], "");

    change(&site, &ana, &[("bio", &"é".repeat(160))], avatar).await.ok();
    assert_eq!(site.stored.names().len(), 1);
    change(&site, &ana, &[("clear_avatar", "true"), ("bio", "")], &[]).await.ok();
    let own = site.get("/api/profile/me", &ana).await.ok();
    assert_eq!((&own["avatar_url"], &own["bio"]), (&json!(""), &json!("")));
    let noted: i64 = sqlx::query_scalar("SELECT count(*) FROM deleted_files").fetch_one(site.db()).await.unwrap();
    assert_eq!(noted, 1, "the old photo waits to be deleted");
}

#[sqlx::test(migrations = "./migrations")]
async fn nobody_moves_to_another_faculty(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    site.run(&format!("UPDATE users SET faculty_id = 1 WHERE user_id = {}", ana.id)).await;
    change(&site, &ana, &[("bio", "hi"), ("faculty_id", "2")], &[]).await.ok();
    assert_eq!(site.number(&format!("SELECT faculty_id FROM users WHERE user_id = {}", ana.id)).await, 1);
}
