use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn likes_and_reposts_of_a_post_are_one_row_each_and_name_who_still_does(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let one = site.student("one").await;
    let two = site.student("two").await;
    let post = site.write_post(&ana, "my post").await;
    act(&site, &ana, post, "like").await.ok();
    assert_eq!(notices(&site, &ana, "").await.len(), 0, "nothing about what you did yourself");
    for who in [&one, &two] {
        act(&site, who, post, "like").await.ok();
        site.settled().await;
        act(&site, who, post, "repost").await.ok();
        site.settled().await;
    }
    act(&site, &one, post, "bookmark").await.ok();
    let list = notices(&site, &ana, "").await;
    assert_eq!(kinds(&list), ["repost", "like"]);
    for notice in &list {
        assert_eq!(notice["actor"]["username"], "two");
        assert_eq!(notice["others"], 1);
        assert_eq!(notice["reference_id"], post);
        assert_eq!(notice["text"], "my post");
    }
    undo(&site, &two, post, "unlike").await.ok();
    let list = notices(&site, &ana, "").await;
    assert_eq!((&list[1]["actor"]["username"], &list[1]["others"]), (&json!("one"), &json!(0)));
    undo(&site, &one, post, "unlike").await.ok();
    assert_eq!(kinds(&notices(&site, &ana, "").await), ["repost"], "an undone like is not shown");
    act(&site, &one, post, "like").await.ok();
    assert_eq!(kinds(&notices(&site, &ana, "").await), ["like", "repost"], "a new like moves the row up");
    assert_eq!(number(&site, "SELECT count(*) FROM notifications").await, 2);

    site.put("/api/user-settings/me/like-notices", &ana, json!({ "on": false })).await.ok();
    assert_eq!(kinds(&notices(&site, &ana, "").await), ["repost"]);
    let other = site.write_post(&ana, "second").await;
    act(&site, &one, other, "like").await.ok();
    site.settled().await;
    assert_eq!(number(&site, "SELECT count(*) FROM notifications WHERE type = 'like'").await, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn answers_quotes_and_mentions_tell_each_person_once(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let caca = site.student("caca").await;
    let post = site.write_post(&ana, "question @ana @nobody").await;
    let answer = post_id(&reply(&site, &bella, post, "@ana @Caca look, @bella").await.ok());
    let id = post.to_string();
    let quote = post_id(&write(&site, &caca, &[("content", "so @ana"), ("quote_id", &id)]).await.ok());
    let list = notices(&site, &ana, "").await;
    assert_eq!(kinds(&list), ["quote", "comment"]);
    assert_eq!((&list[0]["reference_id"], &list[1]["reference_id"]), (&json!(quote), &json!(answer)));
    assert_eq!(kinds(&notices(&site, &caca, "").await), ["mention"]);
    assert_eq!(notices(&site, &bella, "").await.len(), 0);
    assert_eq!(number(&site, "SELECT count(*) FROM notifications").await, 3);
    assert_eq!(kinds(&notices(&site, &ana, "filter=quotes").await), ["quote"]);
    assert_eq!(kinds(&notices(&site, &ana, "filter=replies").await), ["comment"]);
    assert_eq!(kinds(&notices(&site, &caca, "filter=mentions").await), ["mention"]);
    assert_eq!(notices(&site, &ana, "filter=follows").await.len(), 0);
    site.get("/api/notifications?filter=everything", &ana).await.refused(400, "bad_request");
    site.delete(&format!("/api/threads/{answer}"), &bella).await.ok();
    assert_eq!(kinds(&notices(&site, &ana, "").await), ["quote"], "a deleted post has no notice");
}

#[sqlx::test(migrations = "./migrations")]
async fn nobody_hears_from_those_they_blocked_or_muted_or_about_what_they_cannot_see(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let muted = site.student("muted").await;
    let blocked = site.student("blocked").await;
    let owner = site.student("owner").await;
    let post = site.write_post(&ana, "x").await;
    reply(&site, &muted, post, "before").await.ok();
    reply(&site, &blocked, post, "before").await.ok();
    assert_eq!(notices(&site, &ana, "").await.len(), 2);
    site.post(&format!("/api/users/{}/mute", muted.id), &ana, Value::Null).await.ok();
    site.post(&format!("/api/users/{}/block", ana.id), &blocked, Value::Null).await.ok();
    assert_eq!(notices(&site, &ana, "").await.len(), 0);
    assert_eq!(unread(&site, &ana).await, 0);
    let rows = "SELECT count(*) FROM notifications";
    reply(&site, &muted, post, "after @ana").await.ok();
    site.settled().await;
    assert_eq!(number(&site, rows).await, 2);

    // A mention in a post of a private account says nothing to a stranger.
    site.put("/api/user-settings/me", &owner, json!({ "is_private": true })).await.ok();
    site.write_post(&owner, "psst @ana").await;
    assert_eq!(notices(&site, &ana, "").await.len(), 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn follows_and_requests_are_told_and_go_when_taken_back(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    site.follow(&bella, &ana).await;
    let list = notices(&site, &ana, "filter=follows").await;
    assert_eq!(kinds(&list), ["follow"]);
    assert_eq!(list[0]["actor"]["username"], "bella");
    assert_eq!(list[0]["actor"]["is_following"], false);
    site.delete(&format!("/api/users/{}/unfollow", ana.id), &bella).await.ok();
    assert_eq!(notices(&site, &ana, "").await.len(), 0);

    site.put("/api/user-settings/me", &ana, json!({ "is_private": true })).await.ok();
    site.post(&format!("/api/users/{}/follow", ana.id), &bella, Value::Null).await.ok();
    assert_eq!(kinds(&notices(&site, &ana, "").await), ["follow_request"]);
    site.post(&format!("/api/follows/me/requests/{}", bella.id), &ana, Value::Null).await.ok();
    // Bella follows again, so the notice about the first time is true again.
    assert_eq!(kinds(&notices(&site, &ana, "").await), ["follow"]);
    assert_eq!(kinds(&notices(&site, &bella, "").await), ["follow_accepted"]);
}

#[sqlx::test(migrations = "./migrations")]
async fn an_event_answer_and_a_removed_post_reach_their_owner(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let event = sqlx::query_scalar(
        "INSERT INTO events (user_id, title, status, start_time, end_time)
        VALUES ($1, 'Fair', 'approved', now() + interval '9 days', now() + interval '10 days') RETURNING id",
    )
    .bind(ana.id)
    .fetch_one(site.db())
    .await
    .unwrap();
    let mut db = site.db().acquire().await.unwrap();
    let saved = activity::save_about_event(&mut db, Kind::EventApproved, event).await.unwrap();
    saved.announce(&site.app).await;
    let report = sqlx::query_scalar(
        "INSERT INTO reports (about, reported_user_id, post_text, violation_id, explanation)
        SELECT 'post', $1, 'the words', id, 'because' FROM violations LIMIT 1 RETURNING id",
    )
    .bind(ana.id)
    .fetch_one(site.db())
    .await
    .unwrap();
    activity::save_post_removed(&mut db, report).await.unwrap().announce(&site.app).await;
    drop(db);
    let list = notices(&site, &ana, "").await;
    assert_eq!(kinds(&list), ["post_removed", "event_approved"]);
    assert_eq!(list[0]["text"], "the words");
    assert_eq!(list[1]["title"], "Fair");
    run(&site, "UPDATE events SET status = 'cancelled'").await;
    assert_eq!(kinds(&notices(&site, &ana, "").await), ["post_removed"]);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_community_request_reaches_the_admin_and_its_answer_the_student(db: PgPool) {
    let site = Site::new(db).await;
    let (admin, student) = (site.student("admin").await, site.student("student").await);
    let community = site.community(&admin, "Chess", "PRIVATE").await;
    let ask = format!("/api/communities/{community}/requests");
    site.post(&ask, &student, Value::Null).await.ok();
    let told = notices(&site, &admin, "").await;
    assert_eq!(kinds(&told), ["community_request"]);
    assert_eq!(told[0]["reference_id"], community);
    site.delete(&ask, &student).await.ok();
    assert!(notices(&site, &admin, "").await.is_empty(), "taken back");
    site.join(community, &admin, &student).await;
    assert_eq!(kinds(&notices(&site, &student, "").await), ["community_accepted"]);
}
