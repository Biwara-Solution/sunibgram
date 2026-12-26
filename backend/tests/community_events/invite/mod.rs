use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn leaving_a_private_community_ends_its_invitations(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, guest) = (site.student("owner").await, site.student("guest").await);
    let community = site.community(&owner, "Secret", "PRIVATE").await;
    site.join(community, &owner, &guest).await;
    let event = make(&site, community, &owner, &[guest.id]).await;
    site.get(&format!("/api/community-events/{event}"), &guest).await.ok();

    site.delete(&format!("/api/communities/{community}/leave"), &guest).await.ok();
    refused_everything(&site, event, &guest).await;
    assert!(listed(&site, community, &guest).await.is_empty());
    let shown = site.get(&format!("/api/community-events/{event}"), &owner).await.ok();
    assert!(ids(&shown["invitees"], "user_id").is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn only_people_who_may_come_can_be_invited(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, banned, outsider) =
        (site.student("owner").await, site.student("banned").await, site.student("outsider").await);
    let community = site.community(&owner, "Secret", "PRIVATE").await;
    site.put(&format!("/api/communities/{community}/bans/{}", banned.id), &owner, json!({})).await.ok();
    let path = format!("/api/communities/{community}/community-events");
    let picture = photo();
    let banner: [(&str, &str, &[u8]); 1] = [("banner", "b.png", &picture)];

    for (who, code) in
        [(outsider.id, "invitee_not_member"), (banned.id, "invitee_banned"), (999_999_999, "invalid_invitee")]
    {
        send_event(&site, Method::POST, &path, &owner, LATER, Some(&[who]), &banner).await.refused(400, code);
    }
    let backwards = ("2030-01-01 11:00", "2030-01-01 10:00");
    send_event(&site, Method::POST, &path, &owner, backwards, None, &banner).await.refused(400, "end_before_start");
    assert_eq!(site.number("SELECT count(*) FROM community_events").await, 0);
    assert!(site.stored.names().is_empty(), "{:?}", site.stored.names());

    let event = make(&site, community, &owner, &[]).await;
    let at = format!("/api/community-events/{event}");
    send_event(&site, Method::PUT, &at, &owner, LATER, Some(&[outsider.id]), &banner)
        .await
        .refused(400, "invitee_not_member");
    assert!(site.stored.names().is_empty(), "{:?}", site.stored.names());
}

#[sqlx::test(migrations = "./migrations")]
async fn a_withdrawn_invitation_takes_its_notice_along(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, one, two) = (site.student("owner").await, site.student("one").await, site.student("two").await);
    let community = site.community(&owner, "Chess", "PUBLIC").await;
    let event = make(&site, community, &owner, &[one.id, two.id, two.id]).await;
    let at = format!("/api/community-events/{event}");
    assert_eq!(told(&site, "community_event_invite", event).await, [one.id, two.id]);

    send_event(&site, Method::PUT, &at, &owner, LATER, Some(&[two.id]), &[]).await.ok();
    assert_eq!(told(&site, "community_event_invite", event).await, [two.id]);
    // A form without the field keeps the guests, an empty one takes them all out.
    let kept = send_event(&site, Method::PUT, &at, &owner, LATER, None, &[]).await.ok();
    assert_eq!(ids(&kept["invitees"], "user_id"), [two.id]);
    let none = send_event(&site, Method::PUT, &at, &owner, LATER, Some(&[]), &[]).await.ok();
    assert!(ids(&none["invitees"], "user_id").is_empty());
    assert!(told(&site, "community_event_invite", event).await.is_empty());
}
