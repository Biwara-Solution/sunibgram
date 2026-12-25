use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_repost_stands_for_the_post_behind_it(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let post = site.write_post(&ana, "origin").await;
    act(&site, &bella, post, "repost").await.ok();
    let repost = number(&site, "SELECT max(thread_id) FROM threads").await;
    for action in ["like", "bookmark", "repost"] {
        act(&site, &ana, repost, action).await.ok();
    }
    let shown = read(&site, &ana, repost).await.ok();
    assert_eq!(shown["original_thread_id"], post);
    assert_eq!(shown["reposted_by_username"], "bella");
    assert_eq!(shown["content"], "origin");
    assert_eq!(shown["stats"]["likes"], 1);
    assert_eq!(shown["stats"]["reposts"], 2);
    for flag in ["is_liked", "is_bookmarked", "is_reposted"] {
        assert_eq!(shown[flag], true, "{flag}");
    }
    let quote = write(&site, &ana, &[("content", "so"), ("quote_id", &repost.to_string())]).await.ok();
    assert_eq!(quote["quote"]["id"], post);
    for action in ["unlike", "unbookmark", "unrepost"] {
        undo(&site, &ana, repost, action).await.ok();
    }
    let shown = read(&site, &ana, post).await.ok();
    assert_eq!((&shown["stats"]["likes"], &shown["stats"]["reposts"]), (&json!(0), &json!(1)));
}
