use serde_json::{Value, json};
use sqlx::PgPool;

use crate::site::{Answer, Person, Site, ids};

async fn make(site: &Site, who: &Person, name: &str) -> Answer {
    site.post("/api/bookmark-collections", who, json!({ "name": name })).await
}

async fn made(site: &Site, who: &Person, name: &str) -> i64 {
    make(site, who, name).await.ok()["collection_id"].as_i64().unwrap()
}

async fn put_in(site: &Site, who: &Person, collection: i64, post: i64) -> Answer {
    site.post(&format!("/api/bookmark-collections/{collection}/threads"), who, json!({ "thread_id": post })).await
}

#[sqlx::test(migrations = "./migrations")]
async fn the_number_on_a_collection_follows_the_saved_posts(db: PgPool) {
    let site = Site::new(db).await;
    let (who, author) = (site.student("who").await, site.student("author").await);
    let (first, second) = (site.write_post(&author, "1").await, site.write_post(&author, "2").await);
    let folder = made(&site, &who, "Study").await;
    let at = format!("/api/bookmark-collections/{folder}");
    let saves = format!("SELECT bookmark_count::bigint FROM threads WHERE thread_id = {first}");
    let check = async |count: i64, has: bool| {
        let list = site.get(&format!("/api/bookmark-collections?post_id={first}"), &who).await.ok();
        assert_eq!((&list["data"][0]["item_count"], &list["data"][0]["has_post"]), (&json!(count), &json!(has)));
        list["saved_count"].as_i64().unwrap()
    };

    let (a, b) = tokio::join!(put_in(&site, &who, folder, first), put_in(&site, &who, folder, first));
    a.ok();
    b.ok();
    assert_eq!(check(1, true).await, 1, "putting it in also saves it");
    assert_eq!(site.number(&saves).await, 1);
    put_in(&site, &who, folder, second).await.ok();
    let posts = site.get(&format!("{at}/threads"), &who).await.ok();
    assert_eq!(ids(&posts["data"], "id").len(), 2);

    site.delete(&format!("{at}/threads/{second}"), &who).await.ok();
    assert_eq!(check(1, true).await, 2, "out of the folder and still saved");
    site.delete(&format!("/api/threads/{first}/unbookmark"), &who).await.ok();
    assert_eq!(check(0, false).await, 1);
    assert_eq!(site.number(&saves).await, 0);

    put_in(&site, &who, folder, first).await.ok();
    site.delete(&at, &who).await.ok();
    assert_eq!(site.number("SELECT count(*) FROM bookmarks").await, 2, "the posts stay saved");
    site.get(&at, &who).await.refused(404, "collection_not_found");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_collection_is_only_for_its_owner(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, other) = (site.student("owner").await, site.student("other").await);
    let folder = made(&site, &owner, "Study").await;
    let at = format!("/api/bookmark-collections/{folder}");
    let post = site.write_post(&other, "x").await;

    site.get(&at, &other).await.refused(403, "not_your_collection");
    site.get(&format!("{at}/threads"), &other).await.refused(403, "not_your_collection");
    put_in(&site, &other, folder, post).await.refused(403, "not_your_collection");
    site.patch(&at, &other, json!({ "name": "Mine" })).await.refused(403, "not_your_collection");
    site.delete(&format!("{at}/threads/{post}"), &other).await.refused(403, "not_your_collection");
    site.delete(&at, &other).await.refused(403, "not_your_collection");
    let list = site.get("/api/bookmark-collections", &other).await.ok();
    assert_eq!(list["data"], json!([]));

    // A post that the owner may not see cannot be put in.
    site.block(&other, &owner).await;
    put_in(&site, &owner, folder, post).await.refused(404, "post_not_found");
    assert_eq!(site.number("SELECT count(*) FROM bookmarks").await, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn fifty_collections_with_their_own_names_are_the_most(db: PgPool) {
    let site = Site::new(db).await;
    let (who, other) = (site.student("who").await, site.student("other").await);
    let study = made(&site, &who, " Study ").await;
    make(&site, &who, "Study").await.refused(400, "collection_name_taken");
    make(&site, &other, "Study").await.ok();
    make(&site, &who, " ").await.refused(400, "name_required");
    make(&site, &who, &"a".repeat(51)).await.refused(400, "name_too_long");
    let second = made(&site, &who, "Food").await;
    let at = format!("/api/bookmark-collections/{second}");
    site.patch(&at, &who, json!({ "name": "Study" })).await.refused(400, "collection_name_taken");
    site.patch(&at, &who, json!({ "name": "Meals", "description": "d" })).await.ok();
    let shown = site.get(&at, &who).await.ok();
    assert_eq!((&shown["name"], &shown["description"]), (&json!("Meals"), &json!("d")));
    let list = site.get("/api/bookmark-collections", &who).await.ok();
    assert_eq!(ids(&list["data"], "id"), [second, study], "newest first");

    site.run(&format!(
        "INSERT INTO bookmark_collections (user_id, name) SELECT {}, 'n' || n FROM generate_series(1, 47) n",
        who.id
    ))
    .await;
    let (a, b): (Answer, Answer) = tokio::join!(make(&site, &who, "one"), make(&site, &who, "two"));
    assert_ne!(a.status.is_success(), b.status.is_success(), "{} and {}", a.body, b.body);
    make(&site, &who, "three").await.refused(400, "collection_limit");
    let list: Value = site.get("/api/bookmark-collections", &who).await.ok();
    assert_eq!(list["data"].as_array().unwrap().len(), 50);
}
