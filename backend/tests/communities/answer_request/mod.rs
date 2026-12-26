use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_request_is_answered_once(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, asking, outsider) =
        (site.student("owner").await, site.student("asking").await, site.student("outsider").await);
    let community = site.community(&owner, "Secret", "PRIVATE").await;
    let open = site.community(&owner, "Open", "PUBLIC").await;
    let at = format!("/api/communities/{community}");
    let ask = format!("{at}/requests");
    let approve = format!("{at}/requests/{}/approve", asking.id);
    let decline = format!("{at}/requests/{}/decline", asking.id);

    site.post(&format!("{at}/join"), &asking, Value::Null).await.refused(400, "community_private");
    site.post(&format!("/api/communities/{open}/requests"), &asking, Value::Null)
        .await
        .refused(400, "community_public");
    site.post(&ask, &owner, Value::Null).await.refused(400, "already_member");
    site.post(&ask, &asking, Value::Null).await.ok();
    site.post(&ask, &asking, Value::Null).await.refused(400, "request_pending");
    assert_eq!(site.get(&at, &asking).await.ok()["is_requested"], true);
    site.post(&decline, &owner, Value::Null).await.ok();
    site.post(&decline, &owner, Value::Null).await.refused(404, "request_not_found");
    site.post(&approve, &owner, Value::Null).await.refused(404, "request_not_found");
    assert_eq!(site.get(&at, &asking).await.ok()["is_requested"], false);

    site.post(&ask, &asking, Value::Null).await.ok();
    let waiting = site.get(&ask, &owner).await.ok();
    assert_eq!(ids(&waiting["data"], "user_id"), [asking.id]);
    let (a, b) = tokio::join!(site.post(&approve, &owner, Value::Null), site.post(&approve, &owner, Value::Null));
    assert_ne!(a.status.is_success(), b.status.is_success(), "{} and {}", a.body, b.body);
    assert_eq!(count_is_right(&site, community).await, 2);
    site.delete(&ask, &asking).await.refused(404, "request_not_found");

    site.post(&ask, &outsider, Value::Null).await.ok();
    site.delete(&ask, &outsider).await.ok();
    site.delete(&ask, &outsider).await.refused(404, "request_not_found");

    // A block with the person who made it keeps someone out, whoever blocked whom.
    site.block(&owner, &outsider).await;
    site.post(&ask, &outsider, Value::Null).await.refused(403, "blocked");
}
