use futures_util::future::join_all;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::site::{Answer, Person, Site, ids};

async fn make(site: &Site, who: &Person, name: &str, topics: &[&str], people: &[i64], shared: bool) -> Answer {
    let body = json!({ "name": name, "topics": topics, "people": people, "is_public": shared });
    site.post("/api/feeds", who, body).await
}

async fn made(site: &Site, who: &Person, name: &str, topics: &[&str], people: &[i64], shared: bool) -> i64 {
    make(site, who, name, topics, people, shared).await.ok()["id"].as_i64().unwrap()
}

/// Every post of a feed, one page after the other.
async fn posts(site: &Site, feed: i64, who: &Person) -> Vec<i64> {
    let at = format!("/api/feeds/{feed}/threads?limit=1");
    let mut page = site.get(&at, who).await.ok();
    let mut found = ids(&page["data"], "id");
    while let Some(next) = page["meta"]["next_cursor"].as_str().map(str::to_owned) {
        page = site.get(&format!("{at}&cursor={next}"), who).await.ok();
        found.extend(ids(&page["data"], "id"));
    }
    found
}

#[sqlx::test(migrations = "./migrations")]
async fn a_topic_matches_whole_words(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, author) = (site.student("owner").await, site.student("author").await);
    let cpp = site.write_post(&author, "I like C++, really").await;
    let dotted = site.write_post(&author, "see a.b today").await;
    let tagged = site.write_post(&author, "#lab").await;
    for content in ["c is not it", "axb neither", "a label", "xc++", "a.bc"] {
        site.write_post(&author, content).await;
    }
    let feed = made(&site, &owner, "Words", &["c++", "A.B", "#lab"], &[], false).await;
    assert_eq!(posts(&site, feed, &owner).await, [tagged, dotted, cpp]);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_feed_holds_the_posts_of_its_people_and_topics(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, chosen, topical) =
        (site.student("owner").await, site.student("chosen").await, site.student("topical").await);
    let (blocked, leaving) = (site.student("blocked").await, site.student("leaving").await);
    let by_chosen = site.write_post(&chosen, "anything").await;
    let by_topic = site.write_post(&topical, "exam week").await;
    site.write_post(&topical, "nothing of it").await;
    site.write_post(&blocked, "exam too").await;
    site.write_post(&leaving, "exam also").await;
    site.block(&blocked, &owner).await;

    let people = [chosen.id, chosen.id, blocked.id, leaving.id, 999_999_999];
    let feed = made(&site, &owner, "Mine", &["exam"], &people, false).await;
    site.leaves(&leaving).await;
    assert_eq!(posts(&site, feed, &owner).await, [by_topic, by_chosen]);
    let shown = site.get(&format!("/api/feeds/{feed}"), &owner).await.ok();
    assert_eq!(shown["people_count"], 1);
    assert_eq!(ids(&shown["people"], "user_id"), [chosen.id]);

    // A feed whose only person left shows nothing, not everything.
    let empty = made(&site, &owner, "Empty", &[], &[chosen.id], false).await;
    site.leaves(&chosen).await;
    assert!(posts(&site, empty, &owner).await.is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn only_the_owner_changes_a_shared_feed(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, reader, blocked) =
        (site.student("owner").await, site.student("reader").await, site.student("blocked").await);
    let feed = made(&site, &owner, "Lab  reports", &["lab"], &[reader.id], false).await;
    make(&site, &owner, "lab reports", &["lab"], &[], false).await.refused(400, "feed_name_taken");
    make(&site, &owner, "Nothing", &[], &[], false).await.refused(400, "feed_empty");
    let at = format!("/api/feeds/{feed}");
    let body = json!({ "name": "Renamed", "topics": ["lab"], "is_public": true });

    site.get(&at, &reader).await.refused(404, "feed_not_found");
    site.get(&format!("{at}/threads"), &reader).await.refused(404, "feed_not_found");
    site.put(&at, &reader, body.clone()).await.refused(404, "feed_not_found");
    site.post(&format!("{at}/add"), &reader, Value::Null).await.refused(404, "feed_not_found");

    site.put(&at, &owner, body.clone()).await.ok();
    let shown = site.get(&at, &reader).await.ok();
    assert_eq!(
        (&shown["name"], &shown["people_count"], &shown["added"]),
        (&json!("Renamed"), &json!(0), &json!(false))
    );
    assert!(shown.get("people").is_none(), "only the owner gets the names");
    site.put(&at, &reader, body.clone()).await.refused(403, "not_your_feed");
    site.delete(&at, &reader).await.refused(403, "not_your_feed");

    let mine = async |who| ids(&site.get("/api/feeds", who).await.ok()["data"], "id");
    site.post(&format!("{at}/add"), &reader, Value::Null).await.ok();
    site.post(&format!("{at}/add"), &reader, Value::Null).await.ok();
    assert_eq!(mine(&reader).await, [feed]);
    site.block(&owner, &blocked).await;
    site.get(&at, &blocked).await.refused(404, "feed_not_found");

    let order = json!({ "order": [feed.to_string(), "faculty", "following"] });
    site.put("/api/feeds/order", &reader, order.clone()).await.ok();
    assert_eq!(site.get("/api/feeds", &reader).await.ok()["order"], order["order"]);
    let long = json!({ "order": vec!["1"; 43] });
    site.put("/api/feeds/order", &reader, long).await.refused(400, "too_many_feeds");

    // Private again: gone for the reader, who can still take it off the list.
    let private = json!({ "name": "Renamed", "topics": ["lab"] });
    site.put(&at, &owner, private).await.ok();
    assert!(mine(&reader).await.is_empty());
    site.delete(&format!("{at}/add"), &reader).await.ok();
    assert_eq!(site.number("SELECT count(*) FROM feed_followers").await, 0);
    site.put(&at, &owner, body).await.ok();
    site.leaves(&owner).await;
    site.get(&at, &reader).await.refused(404, "feed_not_found");
}

#[sqlx::test(migrations = "./migrations")]
async fn twenty_feeds_are_the_most_also_at_the_same_moment(db: PgPool) {
    let site = Site::new(db).await;
    let (who, other) = (site.student("who").await, site.student("other").await);
    let shared = made(&site, &other, "Shared", &["lab"], &[], true).await;
    site.run(&format!(
        "INSERT INTO feeds (user_id, name, topics) SELECT {}, 'f' || n, '{{lab}}' FROM generate_series(1, 18) n",
        who.id
    ))
    .await;
    site.post(&format!("/api/feeds/{shared}/add"), &who, Value::Null).await.ok();

    let names = ["a", "b", "c", "d"];
    let answers = join_all(names.iter().map(|name| make(&site, &who, name, &["lab"], &[], false))).await;
    assert_eq!(answers.iter().filter(|answer| answer.status.is_success()).count(), 1);
    for answer in answers.into_iter().filter(|answer| !answer.status.is_success()) {
        answer.refused(400, "feed_limit");
    }
    let second = made(&site, &other, "Second", &["lab"], &[], true).await;
    site.post(&format!("/api/feeds/{second}/add"), &who, Value::Null).await.refused(400, "feed_limit");
    // Removing one makes room.
    site.delete(&format!("/api/feeds/{shared}/add"), &who).await.ok();
    site.post(&format!("/api/feeds/{second}/add"), &who, Value::Null).await.ok();
}
