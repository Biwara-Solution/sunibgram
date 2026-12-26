use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_block_ends_both_follows_and_requests_and_hides_both_ways(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    site.follow(&ana, &bella).await;
    site.follow(&bella, &ana).await;
    let block = format!("/api/users/{}/block", bella.id);
    site.post(&format!("/api/users/{}/block", ana.id), &ana, Value::Null).await.refused(400, "block_self");
    site.post("/api/users/999/block", &ana, Value::Null).await.refused(404, "user_not_found");
    let (one, two) = tokio::join!(site.post(&block, &ana, Value::Null), site.post(&block, &ana, Value::Null));
    assert_eq!([one, two].iter().filter(|answer| answer.status.is_success()).count(), 1);
    site.post(&block, &ana, Value::Null).await.refused(400, "already_blocked");
    for person in [&ana, &bella] {
        assert_eq!((followers(&site, person).await, following(&site, person).await), (0, 0));
    }
    follow(&site, &bella, &ana).await.refused(403, "blocked");
    follow(&site, &ana, &bella).await.refused(403, "blocked");
    // The one who blocked can find the other to take it back, and sees no more than the name.
    let shell = profile(&site, &ana, &bella).await.ok();
    assert_eq!((&shell["is_blocked"], &shell["username"]), (&json!(true), &json!("bella")));
    assert_eq!(shell["bio"], "");
    assert_eq!(shell["follower_count"], 0);
    profile(&site, &bella, &ana).await.refused(404, "user_not_found");
    site.get(&format!("/api/profile/{}/username-history", ana.id), &bella).await.refused(404, "user_not_found");
    site.get(&format!("/api/threads/user/{}", ana.id), &bella).await.refused(403, "blocked");
    for list in ["followers", "following"] {
        site.get(&format!("/api/follows/{}/{list}", ana.id), &bella).await.refused(403, "blocked");
    }
    assert_eq!(people(&site.get("/api/users/me/blocks", &ana).await.ok()), [bella.id]);
    assert_eq!(people(&site.get("/api/users/me/blocks", &bella).await.ok()), Vec::<i64>::new());

    let unblock = format!("/api/users/{}/unblock", bella.id);
    site.delete(&unblock, &ana).await.ok();
    site.delete(&unblock, &ana).await.refused(400, "not_blocked");
    profile(&site, &bella, &ana).await.ok();

    private(&site, &ana, true).await;
    follow(&site, &bella, &ana).await.ok();
    site.post(&block, &ana, Value::Null).await.ok();
    assert_eq!(waiting(&site, &ana).await, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn blocked_people_have_pages_without_those_who_are_leaving(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let mut blocked = Vec::new();
    for name in ["one", "two", "three", "four"] {
        let other = site.student(name).await;
        site.post(&format!("/api/users/{}/block", other.id), &ana, Value::Null).await.ok();
        blocked.push(other.id);
    }
    sqlx::query("UPDATE users SET delete_after = now() + interval '1 day' WHERE user_id = $1")
        .bind(blocked[1])
        .execute(site.db())
        .await
        .unwrap();
    let first = site.get("/api/users/me/blocks?limit=2", &ana).await.ok();
    assert_eq!(people(&first), [blocked[3], blocked[2]]);
    let cursor = first["meta"]["next_cursor"].as_str().unwrap();
    let second = site.get(&format!("/api/users/me/blocks?limit=2&cursor={cursor}"), &ana).await.ok();
    assert_eq!(people(&second), [blocked[0]]);
    assert_eq!(second["meta"].get("next_cursor"), None);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_follow_at_the_moment_of_a_block_does_not_stay(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    for turn in 0..10 {
        let other = site.student(&format!("other{turn}")).await;
        let block = format!("/api/users/{}/block", other.id);
        let (blocked, _, _) = tokio::join!(
            site.post(&block, &ana, Value::Null),
            follow(&site, &other, &ana),
            follow(&site, &ana, &other)
        );
        blocked.ok();
        assert_eq!((followers(&site, &ana).await, following(&site, &ana).await), (0, 0), "{turn}");
    }
}
