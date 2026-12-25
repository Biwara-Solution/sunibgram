use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_change_shows_in_the_next_list(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let post = site.write_post(&ana, "before").await;
    let path = format!("/api/threads/user/{}", ana.id);
    let first = async || site.get(&path, &bella).await.ok()["data"][0].clone();
    assert_eq!(first().await["content"], "before");
    act(&site, &bella, post, "like").await.ok();
    assert_eq!(first().await["is_liked"], true);
    assert_eq!(first().await["stats"]["likes"], 1);
    undo(&site, &bella, post, "unlike").await.ok();
    assert_eq!(first().await["is_liked"], false);
    let permission = format!("/api/threads/{post}/reply-permission");
    site.patch(&permission, &ana, json!({ "reply_permission": "FOLLOWING" })).await.ok();
    assert_eq!(first().await["cannot_reply"], true);
    site.delete(&format!("/api/threads/{post}"), &ana).await.ok();
    assert_eq!(list(&site, &bella, &path).await, Vec::<i64>::new());
}
