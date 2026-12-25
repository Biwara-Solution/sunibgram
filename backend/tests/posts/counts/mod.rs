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
    // Both at once: each has to lock the post before its own row.
    for _ in 0..8 {
        for (action, undone) in [("like", "unlike"), ("bookmark", "unbookmark"), ("repost", "unrepost")] {
            let (done, taken_back) = tokio::join!(act(&site, &bella, post, action), undo(&site, &bella, post, undone));
            done.ok();
            taken_back.ok();
        }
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

/// Not after the insert: see `posts::post::hold`.
#[sqlx::test(migrations = "./migrations")]
async fn who_changes_a_post_locks_it_before_anything_else(db: PgPool) {
    let site = Site::new(db).await;
    let (ana, bella) = (site.student("ana").await, site.student("bella").await);
    let post = site.write_post(&ana, "x").await;
    let lock = format!("SELECT thread_id FROM threads WHERE thread_id = {post} FOR UPDATE");
    let waiting = "SELECT count(*) FROM pg_stat_activity WHERE datname = current_database()
        AND wait_event_type = 'Lock' AND query LIKE '%FOR NO KEY UPDATE%'";
    let actions =
        [act(&site, &bella, post, "like"), act(&site, &bella, post, "bookmark"), act(&site, &bella, post, "repost")];
    let while_held = async {
        let mut other = site.db().begin().await.unwrap();
        sqlx::query(AssertSqlSafe(lock)).execute(&mut *other).await.unwrap();
        let all = async { tokio::join!(join_all(actions), reply(&site, &bella, post, "re")) };
        let look = async {
            let mut found = 0;
            for _ in 0..50 {
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                sqlx::query("SELECT pg_stat_clear_snapshot()").execute(&mut *other).await.unwrap();
                found = sqlx::query_scalar::<_, i64>(waiting).fetch_one(&mut *other).await.unwrap();
                if found == 4 {
                    break;
                }
            }
            other.commit().await.unwrap();
            found
        };
        tokio::join!(all, look)
    };
    let ((acted, replied), found) = while_held.await;
    assert_eq!(found, 4);
    acted.into_iter().chain([replied]).for_each(|answer| {
        answer.ok();
    });
}
