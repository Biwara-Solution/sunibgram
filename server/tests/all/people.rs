//! Following, private accounts, blocks, mutes, profiles, usernames and settings.

use axum::http::Method;
use futures_util::future::join_all;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::site::{Person, Site, photo};

async fn number(site: &Site, sql: &'static str, id: i64) -> i64 {
    sqlx::query_scalar(sql).bind(id).fetch_one(site.db()).await.unwrap()
}

async fn followers(site: &Site, who: &Person) -> i64 {
    number(site, "SELECT follower_count::bigint FROM users WHERE user_id = $1", who.id).await
}

async fn following(site: &Site, who: &Person) -> i64 {
    number(site, "SELECT following_count::bigint FROM users WHERE user_id = $1", who.id).await
}

async fn waiting(site: &Site, who: &Person) -> i64 {
    number(site, "SELECT count(*) FROM follow_requests WHERE target_id = $1", who.id).await
}

/// The ids in a list of people.
fn people(answer: &Value) -> Vec<i64> {
    answer["data"].as_array().unwrap().iter().map(|person| person["user_id"].as_i64().unwrap()).collect()
}

async fn follow(site: &Site, who: &Person, whom: &Person) -> crate::site::Answer {
    site.post(&format!("/api/users/{}/follow", whom.id), who, Value::Null).await
}

async fn unfollow(site: &Site, who: &Person, whom: &Person) -> crate::site::Answer {
    site.delete(&format!("/api/users/{}/unfollow", whom.id), who).await
}

async fn private(site: &Site, who: &Person, is_private: bool) {
    site.put("/api/user-settings/me", who, json!({ "is_private": is_private })).await.ok();
}

async fn profile(site: &Site, who: &Person, of: &Person) -> crate::site::Answer {
    site.get(&format!("/api/profile/{}", of.id), who).await
}

async fn change(
    site: &Site,
    who: &Person,
    fields: &[(&str, &str)],
    files: &[(&str, &str, &[u8])],
) -> crate::site::Answer {
    site.form(Method::PUT, "/api/profile/me", Some(who), fields, files).await
}

#[sqlx::test(migrations = "./migrations")]
async fn following_counts_each_person_once(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    follow(&site, &ana, &ana).await.refused(400, "follow_self");
    site.post("/api/users/999/follow", &ana, Value::Null).await.refused(404, "user_not_found");
    let answers = join_all((0..5).map(|_| follow(&site, &ana, &bella))).await;
    assert_eq!(answers.iter().filter(|answer| answer.status.is_success()).count(), 1);
    follow(&site, &ana, &bella).await.refused(400, "already_following");
    assert_eq!((followers(&site, &bella).await, following(&site, &ana).await), (1, 1));
    follow(&site, &bella, &ana).await.ok();
    assert_eq!((followers(&site, &ana).await, following(&site, &bella).await), (1, 1));

    let answers = join_all((0..5).map(|_| unfollow(&site, &ana, &bella))).await;
    assert_eq!(answers.iter().filter(|answer| answer.status.is_success()).count(), 1);
    unfollow(&site, &ana, &bella).await.refused(400, "not_following");
    assert_eq!((followers(&site, &bella).await, following(&site, &ana).await), (0, 0));
}

#[sqlx::test(migrations = "./migrations")]
async fn a_private_account_decides_who_follows_it(db: PgPool) {
    let site = Site::new(db).await;
    let owner = site.student("owner").await;
    let asks = site.student("asks").await;
    let also = site.student("also").await;
    let stranger = site.student("stranger").await;
    private(&site, &owner, true).await;
    for _ in 0..2 {
        assert_eq!(follow(&site, &asks, &owner).await.ok()["requested"], true);
    }
    follow(&site, &also, &owner).await.ok();
    assert_eq!((followers(&site, &owner).await, waiting(&site, &owner).await), (0, 2));
    let mine = site.get("/api/follows/me/requested", &asks).await.ok();
    assert_eq!(mine["user_ids"], json!([owner.id]));
    let list = format!("/api/follows/{}/followers", owner.id);
    site.get(&list, &asks).await.refused(403, "account_private");
    site.get(&format!("/api/follows/{}/following", owner.id), &stranger).await.refused(403, "account_private");
    site.get(&list, &owner).await.ok();

    let accept = |who: i64| format!("/api/follows/me/requests/{who}");
    site.post(&accept(stranger.id), &owner, Value::Null).await.refused(404, "request_not_found");
    // Only the owner of the account answers.
    site.post(&accept(asks.id), &stranger, Value::Null).await.refused(404, "request_not_found");
    let path = accept(asks.id);
    let (one, two) = tokio::join!(site.post(&path, &owner, Value::Null), site.post(&path, &owner, Value::Null));
    assert_eq!([one, two].iter().filter(|answer| answer.status.is_success()).count(), 1);
    assert_eq!((followers(&site, &owner).await, waiting(&site, &owner).await), (1, 1));
    assert_eq!(people(&site.get(&list, &asks).await.ok()), [asks.id]);
    follow(&site, &asks, &owner).await.refused(400, "already_following");

    unfollow(&site, &also, &owner).await.ok();
    assert_eq!(waiting(&site, &owner).await, 0, "a request can be taken back");
    follow(&site, &also, &owner).await.ok();
    site.delete(&accept(also.id), &owner).await.ok();
    site.delete(&accept(also.id), &owner).await.refused(404, "request_not_found");
    assert_eq!((followers(&site, &owner).await, waiting(&site, &owner).await), (1, 0));

    follow(&site, &also, &owner).await.ok();
    private(&site, &owner, false).await;
    assert_eq!((followers(&site, &owner).await, waiting(&site, &owner).await), (2, 0));
    assert_eq!(follow(&site, &stranger, &owner).await.ok()["requested"], false);
    assert_eq!(followers(&site, &owner).await, 3);
}

#[sqlx::test(migrations = "./migrations")]
async fn lists_of_followers_come_page_by_page_without_the_blocked(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let viewer = site.student("viewer").await;
    let mut fans = Vec::new();
    for name in ["fan1", "fan2", "fan3", "fan4", "fan5"] {
        let fan = site.student(name).await;
        site.follow(&fan, &ana).await;
        fans.push(fan);
    }
    let mut seen = Vec::new();
    for page in 1..=3 {
        let answer = site.get(&format!("/api/follows/{}/followers?page={page}&limit=2", ana.id), &viewer).await.ok();
        assert_eq!(answer["meta"]["total"], 5);
        seen.extend(people(&answer));
    }
    let newest_first: Vec<i64> = fans.iter().rev().map(|fan| fan.id).collect();
    assert_eq!(seen, newest_first);
    site.post(&format!("/api/users/{}/block", viewer.id), &fans[0], Value::Null).await.ok();
    let answer = site.get(&format!("/api/follows/{}/followers", ana.id), &viewer).await.ok();
    assert!(!people(&answer).contains(&fans[0].id));
    assert_eq!(answer["meta"]["total"], 5, "the number is the same for everyone");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_block_ends_both_follows_and_requests_and_hides_both_ways(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    site.follow(&ana, &bella).await;
    site.follow(&bella, &ana).await;
    let block = format!("/api/users/{}/block", bella.id);
    site.post(&format!("/api/users/{}/block", ana.id), &ana, Value::Null).await.refused(400, "block_self");
    site.post("/api/users/999/block", &ana, Value::Null).await.refused(404, "user_not_found");
    let (one, two) = tokio::join!(site.post(&block, &ana, Value::Null), site.post(&block, &ana, Value::Null));
    assert_eq!([one, two].iter().filter(|answer| answer.status.is_success()).count(), 1);
    site.post(&block, &ana, Value::Null).await.refused(400, "already_blocked");
    for person in [&ana, &bella] {
        assert_eq!((followers(&site, person).await, following(&site, person).await), (0, 0));
    }
    follow(&site, &bella, &ana).await.refused(403, "blocked");
    follow(&site, &ana, &bella).await.refused(403, "blocked");
    // The one who blocked can find the other to take it back, and sees no more than the name.
    let shell = profile(&site, &ana, &bella).await.ok();
    assert_eq!((&shell["is_blocked"], &shell["username"]), (&json!(true), &json!("bella")));
    assert_eq!(shell["bio"], "");
    assert_eq!(shell["follower_count"], 0);
    profile(&site, &bella, &ana).await.refused(404, "user_not_found");
    site.get(&format!("/api/profile/{}/username-history", ana.id), &bella).await.refused(404, "user_not_found");
    site.get(&format!("/api/threads/user/{}", ana.id), &bella).await.refused(403, "blocked");
    assert_eq!(people(&site.get("/api/users/me/blocks", &ana).await.ok()), [bella.id]);
    assert_eq!(people(&site.get("/api/users/me/blocks", &bella).await.ok()), Vec::<i64>::new());

    let unblock = format!("/api/users/{}/unblock", bella.id);
    site.delete(&unblock, &ana).await.ok();
    site.delete(&unblock, &ana).await.refused(400, "not_blocked");
    profile(&site, &bella, &ana).await.ok();

    private(&site, &ana, true).await;
    follow(&site, &bella, &ana).await.ok();
    site.post(&block, &ana, Value::Null).await.ok();
    assert_eq!(waiting(&site, &ana).await, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_mute_hides_posts_from_one_side_only(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    site.follow(&ana, &bella).await;
    let loud = site.write_post(&bella, "loud").await;
    let quiet = site.write_post(&ana, "quiet").await;
    let mute = format!("/api/users/{}/mute", bella.id);
    site.post(&format!("/api/users/{}/mute", ana.id), &ana, Value::Null).await.refused(400, "mute_self");
    site.post(&mute, &ana, Value::Null).await.ok();
    site.post(&mute, &ana, Value::Null).await.refused(400, "already_muted");
    site.get(&format!("/api/threads/{loud}"), &ana).await.refused(404, "post_not_found");
    site.get(&format!("/api/threads/{quiet}"), &bella).await.ok();
    assert_eq!(profile(&site, &ana, &bella).await.ok()["is_muted"], true);
    assert_eq!(following(&site, &ana).await, 1, "a mute keeps the follow");
    assert_eq!(people(&site.get("/api/users/me/mutes", &ana).await.ok()), [bella.id]);
    let unmute = format!("/api/users/{}/unmute", bella.id);
    site.delete(&unmute, &ana).await.ok();
    site.delete(&unmute, &ana).await.refused(400, "not_muted");
    site.get(&format!("/api/threads/{loud}"), &ana).await.ok();
}

#[sqlx::test(migrations = "./migrations")]
async fn blocked_people_have_pages_without_those_who_are_leaving(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let mut blocked = Vec::new();
    for name in ["one", "two", "three", "four"] {
        let other = site.student(name).await;
        site.post(&format!("/api/users/{}/block", other.id), &ana, Value::Null).await.ok();
        blocked.push(other.id);
    }
    sqlx::query("UPDATE users SET delete_after = now() + interval '1 day' WHERE user_id = $1")
        .bind(blocked[1])
        .execute(site.db())
        .await
        .unwrap();
    let first = site.get("/api/users/me/blocks?limit=2", &ana).await.ok();
    assert_eq!(people(&first), [blocked[3], blocked[2]]);
    let cursor = first["meta"]["next_cursor"].as_str().unwrap();
    let second = site.get(&format!("/api/users/me/blocks?limit=2&cursor={cursor}"), &ana).await.ok();
    assert_eq!(people(&second), [blocked[0]]);
    assert_eq!(second["meta"].get("next_cursor"), None);
}

#[sqlx::test(migrations = "./migrations")]
async fn only_the_owner_reads_the_private_parts_of_a_profile(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let friend = site.student("friend").await;
    change(&site, &ana, &[("bio", "hello\r\nthere"), ("birthday_date", "2000-01-02")], &[]).await.ok();
    site.follow(&bella, &friend).await;
    site.follow(&friend, &ana).await;
    let own = site.get("/api/profile/me", &ana).await.ok();
    assert_eq!(own["email"], "ana@binus.ac.id");
    assert_eq!(own["birthday_date"], "2000-01-02");
    assert_eq!(own["bio"], "hello\nthere");
    let seen = profile(&site, &bella, &ana).await.ok();
    for field in ["email", "birthday_date", "gender"] {
        assert_eq!(seen[field], "", "{field}");
    }
    assert_eq!(seen["followed_by"], json!(["friend"]));
    assert!(seen.get("username_change_available_at").is_none());
    profile(&site, &bella, &bella).await.ok();
    site.get("/api/profile/999", &ana).await.refused(404, "user_not_found");
}

#[sqlx::test(migrations = "./migrations")]
async fn names_and_campus_change_only_now_and_then(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    change(&site, &ana, &[("username", "BELLA")], &[]).await.refused(400, "username_taken");
    change(&site, &ana, &[("username", "a b")], &[]).await.refused(400, "username_letters");
    change(&site, &ana, &[("name", "Ana Putri"), ("username", "ana_p"), ("faculty_location_id", "2")], &[]).await.ok();
    let own = site.get("/api/profile/me", &ana).await.ok();
    for field in ["name_change_available_at", "username_change_available_at", "faculty_location_change_available_at"] {
        assert!(own[field].is_string(), "{field}");
    }
    change(&site, &ana, &[("name", "Ana Again")], &[]).await.refused(400, "name_wait");
    change(&site, &ana, &[("username", "ana_again")], &[]).await.refused(400, "username_wait");
    change(&site, &ana, &[("faculty_location_id", "3")], &[]).await.refused(400, "campus_wait");
    // The same values are no change.
    change(&site, &ana, &[("name", "Ana Putri"), ("username", "ana_p"), ("faculty_location_id", "2")], &[]).await.ok();
    let history = site.get(&format!("/api/profile/{}/username-history", ana.id), &bella).await.ok();
    assert_eq!(history["count"], 1);
    assert_eq!(history["changes"][0]["old_username"], "ana");
    assert_eq!(history["changes"][0]["new_username"], "ana_p");

    sqlx::query("UPDATE profile_field_changes SET changed_at = now() - interval '8 days'")
        .execute(site.db())
        .await
        .unwrap();
    change(&site, &ana, &[("name", "Ana Again"), ("username", "ana_again")], &[]).await.ok();
    change(&site, &ana, &[("faculty_location_id", "3")], &[]).await.refused(400, "campus_wait");
    let history = site.get(&format!("/api/profile/{}/username-history", ana.id), &ana).await.ok();
    assert_eq!(history["changes"][0]["new_username"], "ana_again", "newest first");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_change_that_fails_saves_nothing_and_keeps_no_file(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let _bella = site.student("bella").await;
    let picture = photo();
    let avatar: &[(&str, &str, &[u8])] = &[("avatar", "a.png", &picture)];
    change(&site, &ana, &[("username", "bella"), ("bio", "new")], avatar).await.refused(400, "username_taken");
    change(&site, &ana, &[("clear_avatar", "true")], avatar).await.refused(400, "bad_request");
    change(&site, &ana, &[("bio", &"a".repeat(161))], avatar).await.refused(400, "bio_too_long");
    change(&site, &ana, &[], &[("banner", "b.png", b"<html>")]).await.refused(400, "image_type");
    assert!(site.stored.names().is_empty(), "{:?}", site.stored.names());
    assert_eq!(site.get("/api/profile/me", &ana).await.ok()["bio"], "");

    change(&site, &ana, &[("bio", &"é".repeat(160))], avatar).await.ok();
    assert_eq!(site.stored.names().len(), 1);
    change(&site, &ana, &[("clear_avatar", "true"), ("bio", "")], &[]).await.ok();
    let own = site.get("/api/profile/me", &ana).await.ok();
    assert_eq!((&own["avatar_url"], &own["bio"]), (&json!(""), &json!("")));
    let noted: i64 = sqlx::query_scalar("SELECT count(*) FROM deleted_files").fetch_one(site.db()).await.unwrap();
    assert_eq!(noted, 1, "the old photo waits to be deleted");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_new_student_follows_five_people_or_everyone_first(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let _admin = site.admin("boss").await;
    let bella = site.student("bella").await;
    let caca = site.student("caca").await;
    sqlx::query("UPDATE users SET onboarding_completed = false WHERE user_id = $1")
        .bind(ana.id)
        .execute(site.db())
        .await
        .unwrap();
    private(&site, &caca, true).await;
    let status = site.get("/api/profile/me/onboarding/status", &ana).await.ok();
    assert_eq!(status["required_follows"], 2, "admins do not count");
    let done = "/api/profile/me/onboarding/complete";
    site.follow(&ana, &bella).await;
    site.post(done, &ana, Value::Null).await.refused(400, "follow_more");
    follow(&site, &ana, &caca).await.ok();
    site.post(done, &ana, Value::Null).await.ok();
    assert_eq!(site.get("/api/profile/me", &ana).await.ok()["onboarding_completed"], true);
    for name in ["d1", "d22", "e33", "f44"] {
        site.student(name).await;
    }
    let status = site.get("/api/profile/me/onboarding/status", &bella).await.ok();
    assert_eq!(status["required_follows"], 5);
}

#[sqlx::test(migrations = "./migrations")]
async fn settings_belong_to_one_person(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let usual = site.get("/api/user-settings/me", &ana).await.ok();
    assert_eq!(
        usual,
        json!({ "user_id": ana.id, "is_private": false, "user_theme": "system",
            "like_notices": true, "archive_after_days": 0 })
    );
    site.put("/api/user-settings/me/theme", &ana, json!({ "user_theme": "BLACK" })).await.ok();
    site.put("/api/user-settings/me/theme", &ana, json!({ "user_theme": "blue" })).await.refused(400, "bad_request");
    site.put("/api/user-settings/me/like-notices", &ana, json!({ "on": false })).await.ok();
    let now = site.get("/api/user-settings/me", &ana).await.ok();
    assert_eq!((&now["user_theme"], &now["like_notices"]), (&json!("black"), &json!(false)));
    assert_eq!(site.get("/api/user-settings/me", &bella).await.ok()["user_theme"], "system");
}
