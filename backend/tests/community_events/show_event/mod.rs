use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn only_admins_and_guests_see_an_event(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, guest, member, outsider) = (
        site.student("owner").await,
        site.student("guest").await,
        site.student("member").await,
        site.student("outsider").await,
    );
    let community = site.community(&owner, "Chess", "PUBLIC").await;
    site.join(community, &owner, &guest).await;
    site.join(community, &owner, &member).await;
    let event = make(&site, community, &owner, &[guest.id, outsider.id]).await;
    let at = format!("/api/community-events/{event}");

    assert_eq!(site.get(&at, &owner).await.ok()["is_admin"], true);
    assert_eq!(site.get(&at, &guest).await.ok()["is_admin"], false);
    site.get(&at, &outsider).await.ok();
    assert_eq!(listed(&site, community, &owner).await, [event]);
    assert_eq!(listed(&site, community, &outsider).await, [event], "invited and no member of a public one");
    assert!(listed(&site, community, &member).await.is_empty());
    refused_everything(&site, event, &member).await;
    for who in [&guest, &member] {
        send_event(&site, Method::PUT, &at, who, LATER, None, &[]).await.refused(403, "community_admins_only");
        site.delete(&at, who).await.refused(403, "community_admins_only");
        let new = format!("/api/communities/{community}/community-events");
        send_event(&site, Method::POST, &new, who, LATER, None, &[]).await.refused(403, "community_admins_only");
    }

    site.put(&format!("/api/communities/{community}/bans/{}", guest.id), &owner, json!({})).await.ok();
    refused_everything(&site, event, &guest).await;
    assert!(listed(&site, community, &guest).await.is_empty());
    site.get("/api/community-events/999999", &owner).await.refused(404, "event_not_found");
}
