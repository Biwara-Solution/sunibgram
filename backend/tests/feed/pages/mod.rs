use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn pages_give_every_post_once_also_when_new_ones_arrive(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let viewer = site.student("viewer").await;
    site.follow(&viewer, &ana).await;
    // Several at the same moment, so the id has to decide.
    run(
        &site,
        &format!(
            "INSERT INTO threads (thread_id, user_id, content, created_at, like_count)
        SELECT i, {}, 'needle', now() - (i / 3) * interval '1 minute', i % 4 FROM generate_series(1, 23) i;
        SELECT setval('threads_thread_id_seq', 1000)",
            ana.id
        ),
    )
    .await;
    run(
        &site,
        &format!(
            "INSERT INTO likes (user_id, thread_id, created_at) SELECT {0}, i, now() - (24 - i) * interval '1 second'
            FROM generate_series(1, 23) i;
        INSERT INTO bookmarks (user_id, thread_id, created_at) SELECT {0}, i, now() - i * interval '1 second'
            FROM generate_series(1, 23) i",
            viewer.id
        ),
    )
    .await;
    let every: Vec<i64> = (1..=23).collect();
    let sorted = |mut ids: Vec<i64>| {
        ids.sort();
        ids
    };
    for path in [
        "/api/threads/following".to_owned(),
        format!("/api/threads/user/{}", ana.id),
        "/api/explore/latest?q=needle".to_owned(),
        "/api/explore/top?q=needle".to_owned(),
        "/api/likes".to_owned(),
        "/api/bookmarks".to_owned(),
        "/api/threads".to_owned(),
    ] {
        assert_eq!(sorted(pages(&site, &viewer, &path, 5).await), every, "{path}");
    }
    // Liked and saved lists are in the order of the action.
    assert_eq!(list(&site, &viewer, "/api/likes?limit=3").await, [23, 22, 21]);
    assert_eq!(list(&site, &viewer, "/api/bookmarks?limit=3").await, [1, 2, 3]);

    let first = site.get("/api/threads/following?limit=5", &viewer).await.ok();
    site.write_post(&ana, "newer").await;
    let cursor = first["meta"]["next_cursor"].as_str().unwrap();
    let second = list(&site, &viewer, &format!("/api/threads/following?limit=5&cursor={cursor}")).await;
    assert!(second.iter().all(|id| !ids(&first).contains(id)));
    site.get("/api/threads/following?cursor=nonsense", &viewer).await.refused(400, "bad_request");
    for cursor in ["r.x.1", "nonsense", "z.0123456789ab.1"] {
        site.get(&format!("/api/threads?cursor={cursor}"), &viewer).await.refused(400, "bad_request");
    }
}
