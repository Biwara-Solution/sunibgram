use super::*;
use sunibgram::features::posts::score_posts;

#[sqlx::test(migrations = "./migrations")]
async fn scores_follow_the_reactions_without_waiting_for_a_post_in_use(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    run(
        &site,
        &format!(
            "INSERT INTO threads (thread_id, user_id, content, like_count, comment_count, repost_count, bookmark_count,
            share_count, created_at)
        SELECT i, {}, 'x', 1, 1, 1, 1, 1, now() - (i = 4)::int * interval '8 days' FROM generate_series(1, 4) i",
            ana.id
        ),
    )
    .await;
    let scores = async || {
        let scores: Vec<f64> =
            sqlx::query_scalar("SELECT feed_score FROM threads ORDER BY thread_id").fetch_all(site.db()).await.unwrap();
        scores
    };
    let mut busy = site.db().begin().await.unwrap();
    sqlx::query("UPDATE threads SET view_count = view_count + 1 WHERE thread_id = 2")
        .execute(&mut *busy)
        .await
        .unwrap();
    let job = score_posts::score_posts(site.app.clone());
    tokio::time::timeout(std::time::Duration::from_secs(5), job).await.expect("the job does not wait").unwrap();
    assert_eq!(scores().await, [15.0, 0.0, 15.0, 0.0]);
    busy.rollback().await.unwrap();
    score_posts::score_posts(site.app.clone()).await.unwrap();
    assert_eq!(scores().await, [15.0, 15.0, 15.0, 0.0]);
}
