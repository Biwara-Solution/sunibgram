use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn at_most_three_communities_stay_on_top(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, who) = (site.student("owner").await, site.student("who").await);
    let mut communities = Vec::new();
    for name in ["One", "Two", "Three", "Four", "Five"] {
        communities.push(site.community(&owner, name, "PUBLIC").await);
    }
    let secret = site.community(&owner, "Secret", "PRIVATE").await;
    let pin = |community: i64| format!("/api/communities/{community}/pin");

    site.post(&pin(secret), &who, Value::Null).await.refused(400, "members_only");
    let paths: Vec<String> = communities.iter().map(|&id| pin(id)).collect();
    let answers = join_all(paths.iter().map(|path| site.post(path, &who, Value::Null))).await;
    assert_eq!(answers.iter().filter(|answer| answer.status.is_success()).count(), 3);
    for answer in answers.into_iter().filter(|answer| !answer.status.is_success()) {
        answer.refused(400, "too_many_pins");
    }
    let pins = format!("SELECT count(*) FROM user_community_pins WHERE user_id = {}", who.id);
    assert_eq!(site.number(&pins).await, 3);

    let lowest = format!("SELECT min(community_id) FROM user_community_pins WHERE user_id = {}", who.id);
    let pinned = site.number(&lowest).await;
    site.post(&pin(pinned), &who, Value::Null).await.refused(400, "already_pinned");
    site.delete(&format!("/api/communities/{pinned}/unpin"), &who).await.ok();
    site.delete(&format!("/api/communities/{pinned}/unpin"), &who).await.refused(400, "not_pinned");

    // Leaving takes the pin along.
    site.join(pinned, &owner, &who).await;
    site.post(&pin(pinned), &who, Value::Null).await.ok();
    site.delete(&format!("/api/communities/{pinned}/leave"), &who).await.ok();
    assert_eq!(site.number(&pins).await, 2);
}
