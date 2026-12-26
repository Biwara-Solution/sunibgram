use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn the_number_of_new_posts_counts_those_of_others_that_the_viewer_may_see(db: PgPool) {
    let site = Site::new(db).await;
    let viewer = site.student("viewer").await;
    let ana = site.student("ana").await;
    let muted = site.student("muted").await;
    site.post(&format!("/api/users/{}/mute", muted.id), &viewer, Value::Null).await.ok();
    let since = site.write_post(&ana, "old").await;
    site.write_post(&ana, "new").await;
    site.write_post(&viewer, "mine").await;
    site.write_post(&muted, "loud").await;
    reply(&site, &ana, since, "re").await.ok();
    let count = async |since: i64| {
        site.get(&format!("/api/threads/feed/new-count?since_id={since}"), &viewer).await.ok()["count"].clone()
    };
    assert_eq!(count(since).await, 1);
    run(
        &site,
        &format!(
            "INSERT INTO threads (thread_id, user_id, content) SELECT i, {}, 'x' FROM generate_series(1000, 1100) i",
            ana.id
        ),
    )
    .await;
    assert_eq!(count(999).await, 100);
    assert_eq!(number(&site, "SELECT count(*) FROM threads").await, 106);
}
