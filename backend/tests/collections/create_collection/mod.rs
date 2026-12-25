use super::*;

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
