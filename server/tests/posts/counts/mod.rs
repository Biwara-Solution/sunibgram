use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn counts_never_drift_from_their_rows(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let post = site.write_post(&ana, "x").await;
    let row = format!("FROM threads WHERE thread_id = {post}");
    for (action, undone, column, rows) in [
        ("like", "unlike", "like_count", format!("SELECT count(*) FROM likes WHERE thread_id = {post}")),
        (
            "bookmark",
            "unbookmark",
            "bookmark_count",
            format!("SELECT count(*) FROM bookmarks WHERE thread_id = {post}"),
        ),
        (
            "repost",
            "unrepost",
            "repost_count",
            format!("SELECT count(*) FROM threads WHERE original_thread_id = {post}"),
        ),
    ] {
        let counter = format!("SELECT {column}::bigint {row}");
        join_all((0..6).map(|_| act(&site, &bella, post, action))).await.into_iter().for_each(|answer| {
            answer.ok();
        });
        assert_eq!((number(&site, &counter).await, number(&site, &rows).await), (1, 1), "{action}");
        join_all((0..6).map(|_| undo(&site, &bella, post, undone))).await.into_iter().for_each(|answer| {
            answer.ok();
        });
        assert_eq!((number(&site, &counter).await, number(&site, &rows).await), (0, 0), "{undone}");
    }
    join_all((0..6).map(|_| reply(&site, &bella, post, "re"))).await.into_iter().for_each(|answer| {
        answer.ok();
    });
    assert_eq!(number(&site, &format!("SELECT comment_count::bigint {row}")).await, 6);
    let mine = number(&site, "SELECT max(thread_id) FROM threads").await;
    site.delete(&format!("/api/threads/{mine}"), &bella).await.ok();
    assert_eq!(number(&site, &format!("SELECT comment_count::bigint {row}")).await, 5);
    act(&site, &bella, post, "share/copy").await.ok();
    assert_eq!(act(&site, &bella, post, "share/copy").await.ok()["share_count"], 2);
}
