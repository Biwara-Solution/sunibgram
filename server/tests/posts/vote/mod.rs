use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_vote_counts_once_and_can_move_until_the_poll_ends(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let (post, a, b) = poll(&site, &ana).await;
    let (other, c, _) = poll(&site, &ana).await;
    let vote = |who: &Person, option: i64| {
        let token = who.token.clone();
        let site = &site;
        async move {
            let path = format!("/api/threads/{post}/poll/vote");
            site.send(Method::POST, &path, Some(&token), None, Some(json!({ "option_id": option }))).await
        }
    };
    vote(&ana, a).await.refused(403, "own_poll");
    vote(&bella, 0).await.refused(400, "bad_request");
    vote(&bella, 999_999).await.refused(404, "option_not_found");
    vote(&bella, c).await.refused(400, "bad_request");
    join_all([a, b, a, b, a, b].map(|option| vote(&bella, option))).await.into_iter().for_each(|answer| {
        answer.ok();
    });
    let counted = format!(
        "SELECT sum(o.vote_count)::bigint FROM thread_poll_options o JOIN thread_polls p USING (poll_id)
        WHERE p.thread_id = {post}"
    );
    assert_eq!(number(&site, &counted).await, 1);
    vote(&bella, b).await.ok();
    let shown = read(&site, &bella, post).await.ok();
    assert_eq!(shown["poll"]["total_votes"], 1);
    assert_eq!(shown["poll"]["user_voted_option_id"], b);
    assert_eq!(shown["poll"]["options"][1]["vote_count"], 1);
    assert_eq!(shown["poll"]["options"][1]["percent"], 100.0);
    assert!(read(&site, &ana, post).await.ok()["poll"].get("user_voted_option_id").is_none());
    run(&site, "UPDATE thread_polls SET ends_at = now() - interval '1 second'").await;
    vote(&bella, a).await.refused(400, "poll_ended");
    let plain = site.write_post(&ana, "no poll").await;
    site.post(&format!("/api/threads/{plain}/poll/vote"), &bella, json!({ "option_id": a }))
        .await
        .refused(404, "poll_not_found");
    assert_ne!(post, other);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_poll_has_a_photo_for_each_answer_or_for_none(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let fields =
        [("poll_question", "?"), ("poll_options", "a"), ("poll_options", "b"), ("poll_duration_seconds", "300")];
    let picture = crate::support::photo();
    let one: (&str, &str, &[u8]) = ("poll_option_images", "a.png", &picture);
    with_files(&site, &ana, &fields, &[one]).await.refused(400, "bad_poll");
    with_files(&site, &ana, &fields, &[one, ("poll_option_images", "b.png", b"text")]).await.refused(400, "image_type");
    assert!(site.stored.names().is_empty());
    let post = post_id(&with_files(&site, &ana, &fields, &[one, one]).await.ok());
    let shown = read(&site, &ana, post).await.ok();
    for option in shown["poll"]["options"].as_array().unwrap() {
        assert!(option["image_url"].as_str().is_some_and(|url| url.ends_with(".png")), "{option}");
    }
    site.delete(&format!("/api/threads/{post}"), &ana).await.ok();
    files::delete_waiting(site.app.clone()).await.unwrap();
    assert!(site.stored.names().is_empty(), "they go with the post");
}
