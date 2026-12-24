//! Notices: who gets one, how they are grouped and counted, and when they go.

use axum::http::Method;
use futures_util::future::join_all;
use serde_json::{Value, json};
use sqlx::PgPool;
use sunibgram::activity::{self, Kind};

use crate::{
    posts::{act, number, reply, run, undo, write},
    site::{Person, Site, post_id},
};

async fn notices(site: &Site, who: &Person, query: &str) -> Vec<Value> {
    site.settled().await;
    let list = site.get(&format!("/api/notifications?{query}"), who).await.ok();
    list["data"].as_array().unwrap().clone()
}

fn kinds(notices: &[Value]) -> Vec<&str> {
    notices.iter().map(|notice| notice["type"].as_str().unwrap()).collect()
}

async fn unread(site: &Site, who: &Person) -> i64 {
    site.settled().await;
    site.get("/api/notifications/new-count", who).await.ok()["count"].as_i64().unwrap()
}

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
async fn the_unread_number_stops_at_100_and_a_notice_is_removed_by_its_owner(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    run(
        &site,
        &format!(
            "INSERT INTO threads (thread_id, user_id, content) SELECT i, {1}, 'x' FROM generate_series(1001, 1105) i;
        INSERT INTO notifications (type, sender_user_id, recipient_user_id, reference_id, created_at)
            SELECT 'quote', {1}, {0}, i, now() - (i % 7) * interval '1 second' FROM generate_series(1001, 1105) i;
        UPDATE user_settings SET activity_read_at = now() - interval '1 minute'",
            ana.id, bella.id
        ),
    )
    .await;
    assert_eq!(unread(&site, &ana).await, 100);
    let mut all = Vec::new();
    let mut query = "limit=20".to_owned();
    loop {
        let page = site.get(&format!("/api/notifications?{query}"), &ana).await.ok();
        all.extend(page["data"].as_array().unwrap().iter().map(|notice| notice["id"].as_i64().unwrap()));
        let Some(cursor) = page["meta"]["next_cursor"].as_str() else { break };
        query = format!("limit=20&cursor={cursor}");
    }
    all.sort();
    all.dedup();
    assert_eq!(all.len(), 105);

    let first = site.get("/api/notifications", &ana).await.ok();
    assert_eq!(first["data"][0]["is_new"], true);
    let since = first["meta"]["new_since"].as_i64().unwrap();
    site.send(Method::POST, "/api/notifications/read", Some(&ana.token), None, None).await.ok();
    assert_eq!(unread(&site, &ana).await, 0);
    assert_eq!(notices(&site, &ana, "").await[0]["is_new"], false);
    // The rows keep their mark for the rest of the visit.
    assert_eq!(notices(&site, &ana, &format!("new_since={since}")).await[0]["is_new"], true);

    let path = format!("/api/notifications/{}", all[0]);
    site.delete(&path, &bella).await.refused(404, "notice_not_found");
    site.delete(&path, &ana).await.ok();
    site.delete(&path, &ana).await.refused(404, "notice_not_found");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_reminder_comes_once_a_day_before_to_those_who_joined_in_time(db: PgPool) {
    let site = Site::new(db).await;
    let organiser = site.student("organiser").await;
    let early = site.student("early").await;
    let late = site.student("late").await;
    run(
        &site,
        &format!(
            "INSERT INTO events (user_id, title, status, start_time, end_time) VALUES
            ({0}, 'Tomorrow', 'approved', now() + interval '20 hours', now() + interval '30 hours'),
            ({0}, 'Next week', 'approved', now() + interval '7 days', now() + interval '8 days'),
            ({0}, 'Not approved', 'pending', now() + interval '20 hours', now() + interval '30 hours');
        INSERT INTO event_participants (user_id, event_id, joined_at)
            SELECT {1}, id, now() - interval '3 days' FROM events;
        INSERT INTO event_participants (user_id, event_id) SELECT {2}, id FROM events",
            organiser.id, early.id, late.id
        ),
    )
    .await;
    let jobs = join_all((0..3).map(|_| activity::remind_of_events(site.app.clone()))).await;
    jobs.into_iter().for_each(|job| job.unwrap());
    activity::remind_of_events(site.app.clone()).await.unwrap();
    assert_eq!(number(&site, "SELECT count(*) FROM notifications").await, 1);
    let list = notices(&site, &early, "filter=communities").await;
    assert_eq!(kinds(&list), ["event_reminder"]);
    assert_eq!(list[0]["title"], "Tomorrow");
    assert!(list[0]["event_start"].is_string());
    assert_eq!(notices(&site, &late, "").await.len(), 0);

    // A new time is a new reminder, on the same row.
    run(&site, "UPDATE events SET start_time = start_time + interval '1 hour' WHERE title = 'Tomorrow'").await;
    activity::remind_of_events(site.app.clone()).await.unwrap();
    assert_eq!(number(&site, "SELECT count(*) FROM notifications").await, 1);
    run(&site, "DELETE FROM event_participants").await;
    assert_eq!(notices(&site, &early, "").await.len(), 0);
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
    activity::tell_about_event(&site.app, Kind::EventApproved, event);
    let report = sqlx::query_scalar(
        "INSERT INTO reports (about, reported_user_id, post_text, violation_id, explanation)
        SELECT 'post', $1, 'the words', id, 'because' FROM violations LIMIT 1 RETURNING id",
    )
    .bind(ana.id)
    .fetch_one(site.db())
    .await
    .unwrap();
    site.settled().await;
    activity::tell_post_removed(&site.app, report);
    let list = notices(&site, &ana, "").await;
    assert_eq!(kinds(&list), ["post_removed", "event_approved"]);
    assert_eq!(list[0]["text"], "the words");
    assert_eq!(list[1]["title"], "Fair");
    run(&site, "UPDATE events SET status = 'cancelled'").await;
    assert_eq!(kinds(&notices(&site, &ana, "").await), ["post_removed"]);
}

#[sqlx::test(migrations = "./migrations")]
async fn old_notices_go_after_half_a_year_and_requests_stay(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    run(
        &site,
        &format!(
            "INSERT INTO notifications (type, sender_user_id, recipient_user_id, reference_id, created_at)
        SELECT kind, {1}, {0}, reference, now() - age * interval '1 day'
        FROM (VALUES ('follow', 1, 181), ('follow', 2, 179), ('follow_request', 3, 400),
            ('community_request', 4, 400), ('mention', 5, 400)) old (kind, reference, age)",
            ana.id, bella.id
        ),
    )
    .await;
    activity::delete_old(site.app.clone()).await.unwrap();
    let left: String =
        sqlx::query_scalar("SELECT string_agg(reference_id::text, ' ' ORDER BY reference_id) FROM notifications")
            .fetch_one(site.db())
            .await
            .unwrap();
    assert_eq!(left, "2 3 4");
}
