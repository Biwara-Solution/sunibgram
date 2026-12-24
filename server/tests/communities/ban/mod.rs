use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_ban_takes_membership_pin_request_and_invitations(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, member, asking) =
        (site.student("owner").await, site.student("member").await, site.student("asking").await);
    let community = site.community(&owner, "Secret", "PRIVATE").await;
    let at = format!("/api/communities/{community}");
    site.join(community, &owner, &member).await;
    site.post(&format!("{at}/pin"), &member, Value::Null).await.ok();
    site.post(&format!("{at}/requests"), &asking, Value::Null).await.ok();
    let invited = member.id.to_string();
    let fields = [
        ("title", "Meeting"),
        ("start_time", "2030-01-01 10:00"),
        ("end_time", "2030-01-01 11:00"),
        ("invitee_user_ids", invited.as_str()),
    ];
    site.form(Method::POST, &format!("{at}/community-events"), Some(&owner), &fields, &[]).await.ok();

    ban(&site, community, &owner, member.id, &"a".repeat(201)).await.refused(400, "reason_too_long");
    ban(&site, community, &owner, 999_999_999, "").await.refused(404, "user_not_found");
    ban(&site, community, &owner, member.id, &"a".repeat(200)).await.ok();
    ban(&site, community, &owner, member.id, "again").await.ok();
    ban(&site, community, &owner, asking.id, "").await.ok();

    assert_eq!(count_is_right(&site, community).await, 1);
    for table in ["user_community_pins", "community_requests", "community_event_invitees"] {
        assert_eq!(site.number(&format!("SELECT count(*) FROM {table}")).await, 0, "{table}");
    }
    let seen = site.get(&at, &member).await.ok();
    assert_eq!((&seen["is_banned"], &seen["role"], &seen["is_requested"]), (&json!(true), &json!(""), &json!(false)));
    site.post(&format!("{at}/requests"), &member, Value::Null).await.refused(403, "banned");
    site.post(&format!("{at}/requests/{}/approve", asking.id), &owner, Value::Null)
        .await
        .refused(404, "request_not_found");

    let banned = site.get(&format!("{at}/bans?limit=1"), &owner).await.ok();
    let rest = site.get(&format!("{at}/bans?limit=1&cursor=2"), &owner).await.ok();
    let mut both = ids(&banned["data"], "user_id");
    both.extend(ids(&rest["data"], "user_id"));
    both.sort();
    assert_eq!(both, [member.id, asking.id]);

    site.delete(&format!("{at}/bans/{}", member.id), &owner).await.ok();
    site.delete(&format!("{at}/bans/{}", member.id), &owner).await.refused(404, "ban_not_found");
    site.join(community, &owner, &member).await;
    assert_eq!(count_is_right(&site, community).await, 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_ban_takes_the_pin_of_someone_who_never_joined(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, visitor) = (site.student("owner").await, site.student("visitor").await);
    let community = site.community(&owner, "Chess", "PUBLIC").await;
    site.post(&format!("/api/communities/{community}/pin"), &visitor, Value::Null).await.ok();

    ban(&site, community, &owner, visitor.id, "").await.ok();
    assert_eq!(site.number("SELECT count(*) FROM user_community_pins").await, 0, "it takes one of the three places");
}
