use axum::http::Method;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::site::{Person, Site, ids};

async fn found(site: &Site, path: &str, who: &Person) -> Vec<i64> {
    ids(&site.get(path, who).await.ok()["data"], "userId")
}

async fn followers(site: &Site, who: &Person, count: i32) {
    site.run(&format!("UPDATE users SET follower_count = {count} WHERE user_id = {}", who.id)).await;
}

#[sqlx::test(migrations = "./migrations")]
async fn a_search_ranks_the_exact_name_followed_people_and_beginnings(db: PgPool) {
    let site = Site::new(db).await;
    let viewer = site.student("viewer").await;
    let exact = site.student("rin").await;
    let followed = site.student("karin").await;
    let start = site.student("rinaldi").await;
    let small = site.student("marina").await;
    let big = site.student("sabrina").await;
    let blocker = site.student("rina").await;
    let blocked = site.student("rinto").await;
    let leaving = site.student("rino").await;
    let _admin = site.admin("rinadmin").await;
    site.follow(&viewer, &followed).await;
    site.follow(&followed, &start).await;
    site.follow(&small, &viewer).await;
    followers(&site, &big, 50).await;
    site.block(&blocker, &viewer).await;
    site.block(&viewer, &blocked).await;
    site.leaves(&leaving).await;

    let want = [exact.id, followed.id, start.id, big.id, small.id];
    assert_eq!(found(&site, "/api/explore/people?q=%40rin", &viewer).await, want);
    let mut pages = Vec::new();
    for page in 1..=3 {
        pages.extend(found(&site, &format!("/api/explore/people?q=rin&limit=2&cursor={page}"), &viewer).await);
    }
    assert_eq!(pages, want);

    let all = site.get("/api/explore/people?q=rin", &viewer).await.ok();
    let person = |id| all["data"].as_array().unwrap().iter().find(|one| one["userId"] == id).unwrap().clone();
    assert_eq!(person(small.id)["follows_you"], true);
    assert_eq!(person(followed.id)["is_following"], true);
    assert_eq!(person(followed.id)["follows_you"], false);
    assert_eq!(person(start.id)["mutual_count"], 1);

    site.get("/api/explore/people?q=%40", &viewer).await.refused(400, "query_required");

    // A block empties the copy of the list at once.
    site.block(&viewer, &big).await;
    assert_eq!(found(&site, "/api/explore/people?q=rin", &viewer).await, [exact.id, followed.id, start.id, small.id]);
}

#[sqlx::test(migrations = "./migrations")]
async fn wildcards_in_a_search_are_letters(db: PgPool) {
    let site = Site::new(db).await;
    let viewer = site.student("viewer").await;
    let underscore = site.student("a_b").await;
    let _other = site.student("axb").await;
    assert_eq!(found(&site, "/api/explore/people?q=a_b", &viewer).await, [underscore.id]);
    assert!(found(&site, "/api/explore/people?q=%25", &viewer).await.is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn communities_show_what_the_viewer_is_to_them(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, viewer, extra) =
        (site.student("owner").await, site.student("viewer").await, site.student("extra").await);
    let big = site.community(&owner, "All about chess", "PUBLIC").await;
    let start = site.community(&owner, "Chess club", "PRIVATE").await;
    let joined = site.community(&owner, "Music", "PUBLIC").await;
    let banned = site.community(&owner, "Chess haters", "PUBLIC").await;
    site.join(big, &owner, &extra).await;
    site.join(joined, &owner, &viewer).await;
    site.put(&format!("/api/communities/{banned}/bans/{}", viewer.id), &owner, json!({})).await.ok();
    site.post(&format!("/api/communities/{start}/requests"), &viewer, Value::Null).await.ok();
    site.post(&format!("/api/communities/{joined}/pin"), &viewer, Value::Null).await.ok();
    let list = async |query: &str| site.get(&format!("/api/explore/communities{query}"), &viewer).await.ok();

    let named = list("?q=chess").await;
    assert_eq!(ids(&named["data"], "community_id"), [start, big], "a name that starts with the word is first");
    let first = &named["data"][0];
    assert_eq!(
        (&first["is_private"], &first["is_requested"], &first["is_join"]),
        (&json!(true), &json!(true), &json!(false))
    );
    let all = list("").await;
    assert_eq!(ids(&all["data"], "community_id"), [big, joined, start], "by size, then by age");
    let mine = list("?membership=joined").await;
    assert_eq!(ids(&mine["data"], "community_id"), [joined]);
    assert_eq!(mine["data"][0]["is_pinned"], true);
    let others = list("?membership=not_joined").await;
    assert_eq!(ids(&others["data"], "community_id"), [big, start]);

    let category = |name: &str| {
        let name = name.to_owned();
        let db = site.db().clone();
        async move {
            sqlx::query_scalar::<_, uuid::Uuid>("SELECT id FROM categories WHERE name = $1")
                .bind(name)
                .fetch_one(&db)
                .await
                .unwrap()
        }
    };
    let (sports, arts) = (category("Sports").await, category("Arts").await);
    site.run(&format!("UPDATE communities SET category_id = '{arts}'")).await;
    site.run(&format!("UPDATE communities SET category_id = '{sports}' WHERE community_id = {start}")).await;
    assert_eq!(ids(&list(&format!("?category={sports}")).await["data"], "community_id"), [start]);
    assert_eq!(ids(&list("?q=sport").await["data"], "community_id"), [start], "the name of the category too");
    site.get("/api/explore/communities?category=x", &viewer).await.refused(400, "invalid_category");
}

#[sqlx::test(migrations = "./migrations")]
async fn topics_are_those_of_a_day_and_of_a_week_when_the_day_is_quiet(db: PgPool) {
    let site = Site::new(db).await;
    let (one, two, hidden) = (site.student("one").await, site.student("two").await, site.student("hidden").await);
    let secret = site.community(&one, "Secret", "PRIVATE").await;
    site.join(secret, &one, &two).await;
    for who in [&one, &two] {
        site.write_post(who, "#exam #food").await;
        let path = format!("/api/communities/{secret}/threads");
        site.form(Method::POST, &path, Some(who), &[("content", "#secret")], &[]).await.ok();
    }
    site.write_post(&one, "#alone").await;
    site.run(&format!("UPDATE users SET is_private = true WHERE user_id = {}", hidden.id)).await;
    site.write_post(&one, "#private").await;
    site.write_post(&hidden, "#private").await;
    let old = [site.write_post(&one, "#old").await, site.write_post(&two, "#old").await];
    site.run(&format!(
        "UPDATE threads SET created_at = now() - interval '3 days' WHERE thread_id IN ({}, {})",
        old[0], old[1]
    ))
    .await;
    let topics = async || {
        site.app.cache.forget(&["topics"]).await;
        let answer = site.get("/api/hashtags/topics", &one).await.ok();
        let names: Vec<String> =
            answer["data"].as_array().unwrap().iter().map(|topic| topic["name"].as_str().unwrap().into()).collect();
        (answer["days"].as_i64().unwrap(), names)
    };

    // Two topics today are too few.
    assert_eq!(topics().await, (7, vec!["exam".to_owned(), "food".to_owned(), "old".to_owned()]));
    site.write_post(&one, "#third").await;
    site.write_post(&two, "#third").await;
    assert_eq!(topics().await, (1, vec!["exam".to_owned(), "food".to_owned(), "third".to_owned()]));
}

#[sqlx::test(migrations = "./migrations")]
async fn suggestions_start_with_people_that_followed_people_follow(db: PgPool) {
    let site = Site::new(db).await;
    let viewer = site.student("viewer").await;
    let friend = site.student("friend").await;
    let known = site.student("known").await;
    let classmate = site.student("classmate").await;
    let anyone = site.student("anyone").await;
    let muted = site.student("muted").await;
    let blocked = site.student("blocked").await;
    let blocker = site.student("blocker").await;
    let leaving = site.student("leaving").await;
    let _admin = site.admin("boss").await;
    site.follow(&viewer, &friend).await;
    for other in [&known, &muted, &blocked, &blocker, &leaving] {
        site.follow(&friend, other).await;
    }
    site.run(&format!(
        "UPDATE users SET faculty_id = (SELECT min(faculty_id) FROM faculties) WHERE user_id IN ({}, {})",
        viewer.id, classmate.id
    ))
    .await;
    site.post(&format!("/api/users/{}/mute", muted.id), &viewer, Value::Null).await.ok();
    site.block(&viewer, &blocked).await;
    site.block(&blocker, &viewer).await;
    site.leaves(&leaving).await;

    let list = site.get("/api/users/suggested?limit=20", &viewer).await.ok();
    assert_eq!(ids(&list["data"], "userId"), [known.id, classmate.id, anyone.id]);
    assert_eq!(list["data"][0]["mutual_count"], 1);
    assert_eq!(found(&site, "/api/users/suggested?limit=1", &viewer).await, [known.id]);
    assert_eq!(found(&site, "/api/users/suggested/preview", &viewer).await, [known.id, classmate.id, anyone.id]);
    assert_eq!(found(&site, "/api/users/onboarding/suggestions?limit=2", &viewer).await, [known.id, classmate.id]);

    // A search of a new student never holds the student, and never more than 10.
    assert!(found(&site, "/api/users/onboarding/suggestions?q=viewer", &viewer).await.is_empty());
    for number in 0..12 {
        site.student(&format!("pal{number}")).await;
    }
    assert_eq!(found(&site, "/api/users/onboarding/suggestions?q=pal&limit=50", &viewer).await.len(), 10);
}

#[sqlx::test(migrations = "./migrations")]
async fn people_are_named_by_username_or_whole_email(db: PgPool) {
    let site = Site::new(db).await;
    let viewer = site.student("viewer").await;
    let sari = site.student("sari").await;
    let muted = site.student("sarah").await;
    let blocker = site.student("sasha").await;
    site.post(&format!("/api/users/{}/mute", muted.id), &viewer, Value::Null).await.ok();
    site.block(&blocker, &viewer).await;
    let named = async |query: &str| {
        let answer = site.get(&format!("/api/threads/mention?q={query}"), &viewer).await.ok();
        let data = answer["data"].as_array().unwrap().clone();
        data.iter().map(|one| one["username"].as_str().unwrap().to_owned()).collect::<Vec<_>>()
    };

    assert_eq!(named("%40sa").await, ["sari"]);
    assert_eq!(named("SARI%40binus.ac.id").await, ["sari"]);
    assert!(named("sari%40binus").await.is_empty());
    assert!(named("sarah%40binus.ac.id").await.is_empty());
    assert!(named("").await.is_empty());

    let share = async |query: &str| {
        ids(&site.get(&format!("/api/users/search-share?q={query}"), &viewer).await.ok()["data"], "user_id")
    };
    assert_eq!(share("sa").await, [sari.id]);
    assert!(share("viewer").await.is_empty(), "nobody shares with themselves");
    assert!(share("").await.is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn a_search_of_posts_needs_words(db: PgPool) {
    let site = Site::new(db).await;
    let (viewer, author) = (site.student("viewer").await, site.student("author").await);
    let plain = site.write_post(&author, "a 100% sure thing").await;
    let other = site.write_post(&viewer, "100 things").await;
    for path in ["/api/explore/top", "/api/explore/latest"] {
        site.get(&format!("{path}?q=%20"), &viewer).await.refused(400, "query_required");
        assert_eq!(ids(&site.get(&format!("{path}?q=100%25"), &viewer).await.ok()["data"], "id"), [plain]);
    }
    let latest = site.get("/api/explore/latest?q=thing", &viewer).await.ok();
    assert_eq!(ids(&latest["data"], "id"), [other, plain]);
    let from = site.get("/api/explore/latest?q=thing&from=%40author", &viewer).await.ok();
    assert_eq!(ids(&from["data"], "id"), [plain]);
    site.block(&author, &viewer).await;
    assert_eq!(ids(&site.get("/api/explore/latest?q=thing", &viewer).await.ok()["data"], "id"), [other]);
}
