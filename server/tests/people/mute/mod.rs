use super::*;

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
