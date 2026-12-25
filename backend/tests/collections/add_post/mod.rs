use super::*;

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
    site.get(&format!("{at}/threads"), &who).await.refused(404, "collection_not_found");
}
