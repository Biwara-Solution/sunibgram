use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn only_an_admin_of_a_community_manages_it(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, member, stranger) =
        (site.student("owner").await, site.student("member").await, site.student("stranger").await);
    let community = site.community(&owner, "Chess", "PUBLIC").await;
    site.join(community, &owner, &member).await;
    let thread = write_in(&site, community, &owner, "first").await;
    let at = format!("/api/communities/{community}");

    for who in [&member, &stranger] {
        edit(&site, community, who, "Taken over", &[], &[]).await.refused(403, "community_admins_only");
        site.delete(&at, who).await.refused(403, "community_admins_only");
        site.get(&format!("{at}/bans"), who).await.refused(403, "community_admins_only");
        site.get(&format!("{at}/requests"), who).await.refused(403, "community_admins_only");
        ban(&site, community, who, owner.id, "").await.refused(403, "community_admins_only");
        site.delete(&format!("{at}/bans/{}", owner.id), who).await.refused(403, "community_admins_only");
        for answer in ["approve", "decline"] {
            let path = format!("{at}/requests/{}/{answer}", stranger.id);
            site.post(&path, who, Value::Null).await.refused(403, "community_admins_only");
        }
        site.post(&format!("{at}/threads/{thread}/pin"), who, Value::Null).await.refused(403, "community_admins_only");
        site.delete(&format!("{at}/threads/{thread}/unpin"), who).await.refused(403, "community_admins_only");
        site.delete(&format!("{at}/threads/{thread}"), who).await.refused(403, "community_admins_only");
        site.delete(&format!("{at}/members/{}", owner.id), who).await.refused(403, "cannot_manage");
        set_role(&site, community, who, who, "ADMIN").await.refused(403, "cannot_manage");
    }
    set_role(&site, community, &owner, &stranger, "ADMIN").await.refused(404, "member_not_found");
    set_role(&site, community, &owner, &member, "OWNER").await.refused(400, "bad_request");
    site.delete("/api/communities/999999", &owner).await.refused(404, "community_not_found");
    site.delete(&format!("{at}/leave"), &stranger).await.refused(404, "member_not_found");
    assert_eq!(count_is_right(&site, community).await, 2);
    assert_eq!(site.get(&at, &stranger).await.ok()["name"], "Chess");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_newer_admin_cannot_manage_an_older_one(db: PgPool) {
    let site = Site::new(db).await;
    let (first, second, third) =
        (site.student("first").await, site.student("second").await, site.student("third").await);
    let community = site.community(&first, "Chess", "PUBLIC").await;
    site.join(community, &first, &second).await;
    site.join(community, &first, &third).await;

    set_role(&site, community, &first, &first, "MEMBER").await.refused(400, "only_community_admin");
    site.delete(&format!("/api/communities/{community}/leave"), &first).await.refused(400, "only_community_admin");
    set_role(&site, community, &first, &second, "ADMIN").await.ok();

    set_role(&site, community, &second, &first, "MEMBER").await.refused(403, "cannot_manage");
    site.delete(&format!("/api/communities/{community}/members/{}", first.id), &second)
        .await
        .refused(403, "cannot_manage");
    ban(&site, community, &second, first.id, "").await.refused(400, "remove_admin_first");
    ban(&site, community, &first, second.id, "").await.refused(400, "remove_admin_first");

    let members = site.get(&format!("/api/communities/{community}/members"), &second).await.ok();
    assert_eq!(ids(&members["data"], "user_id"), [first.id, second.id, third.id], "admins first");
    let manages: Vec<bool> =
        members["data"].as_array().unwrap().iter().map(|one| one["can_manage"].as_bool().unwrap()).collect();
    assert_eq!(manages, [false, false, true]);

    set_role(&site, community, &first, &second, "MEMBER").await.ok();
    assert_eq!(site.get(&format!("/api/communities/{community}"), &second).await.ok()["role"], "MEMBER");
    // An admin again later is newer than one who became admin before.
    set_role(&site, community, &first, &third, "ADMIN").await.ok();
    set_role(&site, community, &first, &second, "ADMIN").await.ok();
    set_role(&site, community, &second, &third, "MEMBER").await.refused(403, "cannot_manage");
    set_role(&site, community, &third, &second, "MEMBER").await.ok();
}

#[sqlx::test(migrations = "./migrations")]
async fn two_admins_who_leave_at_once_leave_one_behind(db: PgPool) {
    let site = Site::new(db).await;
    let (first, second) = (site.student("first").await, site.student("second").await);
    for name in ["One", "Two", "Three"] {
        let community = site.community(&first, name, "PUBLIC").await;
        site.join(community, &first, &second).await;
        set_role(&site, community, &first, &second, "ADMIN").await.ok();
        let leave = format!("/api/communities/{community}/leave");
        let (a, b) = tokio::join!(site.delete(&leave, &first), site.delete(&leave, &second));
        assert_ne!(a.status.is_success(), b.status.is_success(), "{} and {}", a.body, b.body);
        assert_eq!(count_is_right(&site, community).await, 1);
        let admins =
            format!("SELECT count(*) FROM community_members WHERE community_id = {community} AND role = 'ADMIN'");
        assert_eq!(site.number(&admins).await, 1);
    }
}
