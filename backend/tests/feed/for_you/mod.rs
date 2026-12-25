use super::*;
use axum::http::Method;

#[sqlx::test(migrations = "./migrations")]
async fn not_interested_and_seen_three_times_leave_for_you_for_the_end(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let viewer = site.student("viewer").await;
    let seen = site.write_post(&ana, "seen often").await;
    let unwanted = site.write_post(&ana, "unwanted").await;
    let plain = site.write_post(&ana, "plain").await;
    run(
        &site,
        &format!("INSERT INTO post_seen (user_id, thread_id, times, seconds) VALUES ({}, {seen}, 3, 9)", viewer.id),
    )
    .await;
    let hide = format!("/api/threads/{unwanted}/hide");
    act(&site, &viewer, unwanted, "hide").await.ok();
    assert_eq!(list(&site, &viewer, "/api/threads").await, [plain, seen], "seen ones end the feed");
    // Other lists still have it.
    assert_eq!(list(&site, &viewer, &format!("/api/threads/user/{}", ana.id)).await, [plain, unwanted, seen]);
    site.delete(&hide, &viewer).await.ok();
    assert_eq!(list(&site, &viewer, "/api/threads").await.len(), 3);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_visit_of_for_you_keeps_its_order_and_gives_every_post_once(db: PgPool) {
    let site = Site::new(db).await;
    let viewer = site.student("viewer").await;
    let ana = site.student("ana").await;
    site.follow(&viewer, &ana).await;
    // Twelve to rank, and ten too old to rank.
    run(
        &site,
        &format!(
            "INSERT INTO threads (thread_id, user_id, content, like_count, created_at)
        SELECT i, {}, 'x', i % 5, now() - i * interval '1 minute' - (i > 12)::int * interval '400 days'
        FROM generate_series(1, 22) i;
        SELECT setval('threads_thread_id_seq', 1000)",
            ana.id
        ),
    )
    .await;
    let first = site.get("/api/threads?limit=5", &viewer).await.ok();
    assert_eq!(first["meta"]["last_id"], 22);
    let late = site.write_post(&ana, "late").await;
    let mut all = ids(&first);
    let mut cursor = first["meta"]["next_cursor"].as_str().map(str::to_owned);
    while let Some(next) = cursor {
        let page = site.get(&format!("/api/threads?limit=5&cursor={next}"), &viewer).await.ok();
        all.extend(ids(&page));
        cursor = page["meta"]["next_cursor"].as_str().map(str::to_owned);
        assert!(all.len() <= 23, "{all:?}");
    }
    let mut once = all.clone();
    once.sort();
    once.dedup();
    assert_eq!(once.len(), all.len(), "{all:?}");
    assert_eq!(once.iter().filter(|id| **id != late).count(), 22, "{all:?}");
    assert_eq!(list(&site, &viewer, "/api/threads?limit=50").await.len(), 23);
}

#[sqlx::test(migrations = "./migrations")]
async fn for_you_says_why_a_post_is_there(db: PgPool) {
    let site = Site::new(db).await;
    let viewer = site.student("viewer").await;
    let (friend, stranger, classmate) =
        (site.student("friend").await, site.student("stranger").await, site.student("classmate").await);
    let answered = site.student("answered").await;
    run(&site, &format!("UPDATE users SET faculty_id = 1 WHERE user_id IN ({}, {})", viewer.id, classmate.id)).await;
    run(&site, &format!("UPDATE users SET faculty_id = 2 WHERE user_id IN ({}, {})", stranger.id, answered.id)).await;
    site.follow(&viewer, &friend).await;
    let community = site.community(&stranger, "Chess", "PUBLIC").await;
    site.join(community, &stranger, &viewer).await;
    for turn in 0..3 {
        let post = site.write_post(&answered, &format!("old {turn}")).await;
        reply(&site, &viewer, post, "yes").await.ok();
    }
    let from_friend = site.write_post(&friend, "by a friend").await;
    let liked = site.write_post(&stranger, "liked by a friend").await;
    act(&site, &friend, liked, "like").await.ok();
    let faculty = site.write_post(&classmate, "same faculty").await;
    let new = site.write_post(&stranger, "nothing special").await;
    let often = site.write_post(&answered, "by someone the viewer answers").await;
    let inside = format!("/api/communities/{community}/threads");
    let inside = site.form(Method::POST, &inside, Some(&stranger), &[("content", "in a community")], &[]).await;
    let inside = post_id(&inside.ok());

    let feed = site.get("/api/threads?limit=50", &viewer).await.ok();
    let why = |id: i64| {
        let posts = feed["data"].as_array().unwrap();
        posts.iter().find(|post| post["id"] == id).unwrap_or_else(|| panic!("{id} in {feed}"))["reason"].clone()
    };
    assert_eq!(why(from_friend), json!({ "kind": "following" }));
    assert_eq!(why(liked), json!({ "kind": "friends", "count": 1 }));
    assert_eq!(why(faculty), json!({ "kind": "faculty" }));
    assert_eq!(why(new), json!({ "kind": "new" }));
    assert_eq!(why(often), json!({ "kind": "replies" }));
    assert_eq!(why(inside), json!({ "kind": "community" }));
}
