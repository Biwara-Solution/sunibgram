use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn clearing_the_cache_keeps_sign_ins_limits_and_emails(db: PgPool) {
    let site = Site::new(db).await;
    let admin = site.admin("boss").await;
    let hour = Duration::from_secs(60 * 60);
    const KEPT: [&str; 7] = ["session:x", "refresh:x", "ratelimit:x", "email:x", "once:x", "login_alert:x", "mark:x"];
    let keys = KEPT.into_iter().chain(["topics", "person:x"]);
    for key in keys.clone() {
        site.app.cache.set(key, &1, hour).await.unwrap();
    }
    let answer = site.post("/api/admin/cache/clear", &admin, Value::Null).await;
    // The mark that lets the next test use this Redis went with the rest.
    site.app.cache.set("only-for-tests", &1, hour * 24 * 30).await.unwrap();
    answer.ok();
    for key in keys {
        assert_eq!(site.app.cache.get::<i64>(key).await.is_some(), KEPT.contains(&key), "{key}");
    }
    site.get("/api/admin/overview", &admin).await.ok();
}
