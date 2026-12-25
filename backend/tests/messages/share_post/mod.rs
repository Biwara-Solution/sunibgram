use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_shared_post_shows_only_to_those_who_may_see_it(db: PgPool) {
    let site = Site::new(db).await;
    let (author, follower, stranger, blocker) = (
        site.student("author").await,
        site.student("follower").await,
        site.student("stranger").await,
        site.student("blocker").await,
    );
    site.follow(&follower, &author).await;
    let post = site.write_post(&author, "for followers").await;
    site.run(&format!("UPDATE users SET is_private = true WHERE user_id = {}", author.id)).await;
    site.block(&blocker, &follower).await;
    let at = format!("/api/threads/{post}/share/chat");
    let with = |ids: Vec<i64>| json!({ "user_ids": ids, "message": "see this" });

    site.post(&at, &stranger, with(vec![follower.id])).await.refused(404, "post_not_found");
    site.post(&at, &follower, with(vec![])).await.refused(400, "user_ids_required");
    site.post(&at, &follower, with(vec![follower.id])).await.refused(400, "no_recipients");
    site.post(&at, &follower, with(vec![blocker.id])).await.refused(400, "share_failed");
    let shared = site.post(&at, &follower, with(vec![stranger.id, author.id, blocker.id])).await.ok();
    assert_eq!(shared["recipient_count"], 2);
    let shares = format!("SELECT share_count::bigint FROM threads WHERE thread_id = {post}");
    assert_eq!(site.number(&shares).await, 1);

    let room = private(&site, &follower, &stranger).await;
    let seen = messages(&site, room, &follower).await;
    assert_eq!(seen["data"][0]["shared_thread"]["content"], "for followers");
    let hidden = messages(&site, room, &stranger).await["data"][0]["shared_thread"].clone();
    assert_eq!((&hidden["deleted"], &hidden["content"]), (&json!(true), &json!("")));
    assert!(hidden.get("author").is_none(), "{hidden}");
}
