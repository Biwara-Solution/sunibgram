use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn only_the_author_changes_or_deletes_a_post(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let post = site.write_post(&ana, "#Old words").await;
    let path = format!("/api/threads/{post}");
    let permission = format!("{path}/reply-permission");
    let wish = json!({ "reply_permission": "MUTUAL" });
    site.form(Method::PUT, &path, Some(&bella), &[("content", "mine now")], &[]).await.refused(403, "not_yours");
    site.delete(&path, &bella).await.refused(403, "not_yours");
    site.patch(&permission, &bella, wish.clone()).await.refused(403, "not_yours");
    site.form(Method::PUT, &path, Some(&ana), &[("poll_duration_seconds", "300")], &[])
        .await
        .refused(400, "poll_fixed");
    site.form(Method::PUT, &path, Some(&ana), &[("content", "")], &[]).await.refused(400, "post_empty");
    site.form(Method::PUT, &path, Some(&ana), &[("content", &"a".repeat(501))], &[])
        .await
        .refused(400, "content_too_long");
    // Read once, so that a copy exists.
    assert_eq!(read(&site, &bella, post).await.ok()["content"], "#Old words");
    site.form(Method::PUT, &path, Some(&ana), &[("content", "new #words")], &[]).await.ok();
    assert_eq!(read(&site, &bella, post).await.ok()["content"], "new #words");
    let tags: String = sqlx::query_scalar(
        "SELECT string_agg(h.name, ' ') FROM thread_hashtags t JOIN hashtags h ON h.id = t.hashtag_id",
    )
    .fetch_one(site.db())
    .await
    .unwrap();
    assert_eq!(tags, "words");
    site.patch(&permission, &ana, wish.clone()).await.ok();
    assert_eq!(read(&site, &bella, post).await.ok()["reply_permission"], "MUTUAL");

    let answer = post_id(&reply(&site, &ana, post, "re").await.ok());
    site.patch(&format!("/api/threads/{answer}/reply-permission"), &ana, wish).await.refused(400, "bad_request");
    act(&site, &bella, post, "repost").await.ok();
    let repost = number(&site, "SELECT max(thread_id) FROM threads").await;
    site.form(Method::PUT, &format!("/api/threads/{repost}"), Some(&bella), &[("content", "x")], &[])
        .await
        .refused(400, "bad_request");
}

#[sqlx::test(migrations = "./migrations")]
async fn someone_banned_from_a_community_only_deletes_there(db: PgPool) {
    let site = Site::new(db).await;
    let (admin, member) = (site.admin("boss").await, site.student("member").await);
    let community = site.community(&admin, "Chess", "PUBLIC").await;
    site.join(community, &admin, &member).await;
    let form = [("content", "nice")];
    let path = format!("/api/communities/{community}/threads");
    let post = post_id(&site.form(Method::POST, &path, Some(&member), &form, &[]).await.ok());
    let at = format!("/api/threads/{post}");
    site.form(Method::PUT, &at, Some(&member), &[("content", "nicer")], &[]).await.ok();
    site.put(&format!("/api/communities/{community}/bans/{}", member.id), &admin, json!({ "reason": "rude" }))
        .await
        .ok();
    let picture = photo();
    site.form(Method::PUT, &at, Some(&member), &[("content", "rude")], &[("files", "a.png", &picture)])
        .await
        .refused(403, "banned");
    assert!(site.stored.names().is_empty());
    site.delete(&at, &member).await.ok();
}
