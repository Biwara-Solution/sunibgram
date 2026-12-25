use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn following_is_the_same_with_few_and_with_many_followed(db: PgPool) {
    let site = Site::new(db).await;
    let viewer = site.student("viewer").await;
    let ana = site.student("ana").await;
    let hidden = site.student("hidden").await;
    site.follow(&viewer, &ana).await;
    site.follow(&viewer, &hidden).await;
    // Most of the newest posts are hidden, so the first try does not fill the page.
    run(
        &site,
        &format!(
            "INSERT INTO threads (thread_id, user_id, content, created_at)
        SELECT i, CASE WHEN i <= 4 THEN {} ELSE {} END, 'x', now() - (100 - i) * interval '1 minute'
        FROM generate_series(1, 30) i;
        SELECT setval('threads_thread_id_seq', 1000)",
            ana.id, hidden.id
        ),
    )
    .await;
    site.post(&format!("/api/users/{}/mute", hidden.id), &viewer, Value::Null).await.ok();
    let few = pages(&site, &viewer, "/api/threads/following", 3).await;
    assert_eq!(few, [4, 3, 2, 1]);
    run(
        &site,
        &format!(
            "INSERT INTO users (user_id, email, password, user_name, name, role_id)
            SELECT 1000 + i, 'n' || i, '', 'n' || i, 'n', (SELECT role_id FROM users WHERE user_id = {0})
            FROM generate_series(1, 501) i;
        INSERT INTO follows (follower_id, following_id) SELECT {0}, 1000 + i FROM generate_series(1, 501) i",
            viewer.id
        ),
    )
    .await;
    assert_eq!(pages(&site, &viewer, "/api/threads/following", 3).await, few);
}
