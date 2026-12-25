use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_deleted_post_takes_its_reposts_and_leaves_its_answers(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let root = site.write_post(&ana, "root").await;
    let child = post_id(&reply(&site, &bella, root, "child").await.ok());
    let quote = post_id(&write(&site, &bella, &[("content", "look"), ("quote_id", &root.to_string())]).await.ok());
    act(&site, &bella, root, "repost").await.ok();
    for action in ["like", "bookmark"] {
        act(&site, &bella, root, action).await.ok();
    }
    assert_eq!(read(&site, &ana, root).await.ok()["stats"]["comments"], 1);
    site.delete(&format!("/api/threads/{root}"), &ana).await.ok();
    site.delete(&format!("/api/threads/{root}"), &ana).await.refused(404, "post_not_found");
    assert_eq!(number(&site, "SELECT count(*) FROM threads").await, 2);
    assert_eq!(
        number(&site, "SELECT count(*) FROM likes").await + number(&site, "SELECT count(*) FROM bookmarks").await,
        0
    );
    let quoted = read(&site, &bella, quote).await.ok();
    assert_eq!(quoted["quote"], json!({ "id": root, "deleted": true }));
    // The answer is still its author's. Others do not get it in a list: the post could have been private.
    let mine = site.get(&format!("/api/threads/user/{}/replies", bella.id), &bella).await.ok();
    assert_eq!(mine["data"][0]["id"], child);
    let theirs = site.get(&format!("/api/threads/user/{}/replies", bella.id), &ana).await.ok();
    assert_eq!(theirs["data"].as_array().unwrap().len(), 0);
}
