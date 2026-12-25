use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_24_hour_post_ends_and_only_its_author_keeps_it(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let post = post_id(&write(&site, &ana, &[("content", "gone tomorrow"), ("day", "true")]).await.ok());
    let quote = post.to_string();
    reply(&site, &bella, post, "me too").await.refused(400, "answer_with_message");
    reply(&site, &ana, post, "me too").await.refused(400, "answer_with_message");
    write(&site, &bella, &[("content", "look"), ("quote_id", &quote)]).await.refused(400, "day_post_of_other");
    act(&site, &bella, post, "repost").await.refused(400, "day_post_of_other");
    site.get(&format!("/api/threads/{post}/reactions"), &bella).await.refused(403, "day_post_of_other");
    act(&site, &bella, post, "like").await.ok();
    act(&site, &ana, post, "pin").await.refused(400, "cannot_pin");
    let theirs = read(&site, &bella, post).await.ok();
    assert_eq!(theirs["stats"]["likes"], 0);
    assert!(theirs["ends_at"].is_string());
    assert_eq!(read(&site, &ana, post).await.ok()["stats"]["likes"], 1);

    // Archived early, it comes back for the rest of its day only.
    let path = format!("/api/threads/{post}/archive");
    act(&site, &ana, post, "archive").await.ok();
    read(&site, &bella, post).await.refused(404, "post_not_found");
    site.delete(&path, &ana).await.ok();
    let back = read(&site, &bella, post).await.ok();
    assert!(back["ends_at"].is_string());

    run(
        &site,
        "UPDATE threads SET created_at = created_at - interval '25 hours',
        archived_at = archived_at - interval '25 hours'",
    )
    .await;
    posts::forget(&site.app, &[post]).await;
    for viewer in [&ana, &bella] {
        read(&site, viewer, post).await.refused(404, "post_not_found");
        let why = site.get(&format!("/api/threads/{post}/chain"), viewer).await;
        assert_eq!(why.body["hidden"]["reason"], "ended", "{}", why.body);
        why.refused(403, "post_hidden");
    }
    let archived = site.get("/api/threads/archive", &ana).await.ok();
    assert_eq!(archived["data"][0]["id"], post);
    assert_eq!(archived["data"][0]["archive_rule"], "day");
    site.delete(&path, &ana).await.refused(400, "day_post_ended");
}

#[sqlx::test(migrations = "./migrations")]
async fn an_archived_conversation_leaves_every_list_and_comes_back(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let caca = site.student("caca").await;
    site.follow(&bella, &ana).await;
    let root = site.write_post(&ana, "word root").await;
    let child = post_id(&reply(&site, &bella, root, "word child").await.ok());
    let answer = post_id(&reply(&site, &ana, child, "word answer").await.ok());
    act(&site, &caca, answer, "repost").await.ok();
    let repost = number(&site, "SELECT max(thread_id) FROM threads").await;
    for who in [&ana, &bella] {
        act(&site, who, root, "like").await.ok();
        act(&site, who, root, "bookmark").await.ok();
    }
    let paths = [
        "/api/explore/latest?q=word".to_owned(),
        "/api/explore/top?q=word".to_owned(),
        format!("/api/threads/user/{}", ana.id),
        format!("/api/threads/user/{}/replies", bella.id),
        format!("/api/threads/user/{}/reposts", caca.id),
        "/api/threads/following".to_owned(),
        "/api/likes".to_owned(),
        "/api/bookmarks".to_owned(),
        "/api/threads".to_owned(),
    ];
    let conversation = [root, child, answer, repost];
    let found = async |who: &Person| {
        let mut found = 0;
        for path in &paths {
            let list = site.get(path, who).await.ok();
            found += list["data"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|post| conversation.contains(&post["id"].as_i64().unwrap()))
                .count();
        }
        found
    };
    let before = found(&bella).await;
    assert!(before > 8, "{before}");

    act(&site, &bella, root, "archive").await.refused(403, "not_yours");
    act(&site, &bella, child, "archive").await.refused(400, "not_a_post");
    act(&site, &ana, root, "archive").await.ok();
    for who in [&ana, &bella, &caca] {
        assert_eq!(found(who).await, 0, "{}", who.name);
        for post in conversation {
            read(&site, who, post).await.refused(404, "post_not_found");
        }
    }
    let mine = site.get("/api/threads/archive", &ana).await.ok();
    assert_eq!(mine["data"].as_array().unwrap().len(), 1);
    assert_eq!(mine["data"][0]["id"], root);
    assert_eq!(mine["data"][0]["archive_rule"], "author");
    let theirs = site.get("/api/threads/archive", &bella).await.ok();
    assert_eq!(theirs["data"].as_array().unwrap().len(), 0);
    site.delete(&format!("/api/threads/{root}/archive"), &bella).await.refused(403, "not_yours");
    site.delete(&format!("/api/threads/{root}/archive"), &ana).await.ok();
    for post in conversation {
        read(&site, &bella, post).await.ok();
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn old_posts_leave_by_the_rule_of_their_author(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let plain = site.write_post(&ana, "plain").await;
    let back = site.write_post(&ana, "back").await;
    let pinned = site.write_post(&ana, "pinned").await;
    reply(&site, &ana, pinned, "below").await.ok();
    let foreign = site.write_post(&bella, "foreign").await;
    run(&site, "UPDATE threads SET created_at = now() - interval '31 days'").await;
    let fresh = site.write_post(&ana, "fresh").await;
    posts::forget(&site.app, &[plain, back, pinned, foreign]).await;
    act(&site, &ana, pinned, "pin").await.ok();
    act(&site, &ana, back, "archive").await.ok();
    site.delete(&format!("/api/threads/{back}/archive"), &ana).await.ok();

    archive_old::archive_old(&site.app, None).await.unwrap();
    read(&site, &bella, plain).await.ok();
    assert_eq!(site.get("/api/threads/archive/old?days=30", &ana).await.ok()["count"], 1);
    site.get("/api/threads/archive/old?days=31", &ana).await.refused(400, "bad_request");
    site.put("/api/threads/archive/after", &ana, json!({ "days": 7 })).await.refused(400, "bad_request");
    site.put("/api/threads/archive/after", &ana, json!({ "days": 30 })).await.ok();
    read(&site, &bella, plain).await.refused(404, "post_not_found");
    for post in [back, pinned, fresh, foreign] {
        read(&site, &bella, post).await.ok();
    }
    let gone = number(&site, "SELECT count(*) FROM threads WHERE archive_rule = 'age'").await;
    assert_eq!(gone, 1);
    assert_eq!(site.get("/api/user-settings/me", &ana).await.ok()["archive_after_days"], 30);
}
