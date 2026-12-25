use super::*;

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
    let other = made(&site, &owner, "Other", &["other"], &[], false).await;
    site.delete(&format!("/api/feeds/{other}"), &owner).await.ok();
    site.get(&format!("/api/feeds/{other}"), &owner).await.refused(404, "feed_not_found");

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
