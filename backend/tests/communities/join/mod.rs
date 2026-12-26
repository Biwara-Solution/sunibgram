use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn joining_and_being_banned_at_once_ends_banned(db: PgPool) {
    let site = Site::new(db).await;
    let owner = site.student("owner").await;
    let community = site.community(&owner, "Chess", "PUBLIC").await;
    let join = format!("/api/communities/{community}/join");
    for name in ["a", "b", "c", "d"] {
        let who = site.student(name).await;
        let (_, banned) = tokio::join!(site.post(&join, &who, Value::Null), ban(&site, community, &owner, who.id, ""));
        banned.ok();
        assert_eq!(count_is_right(&site, community).await, 1);
        site.post(&join, &who, Value::Null).await.refused(403, "banned");
    }
}
