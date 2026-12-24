use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn who_is_in_a_private_community_is_for_its_members(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, member, outsider) =
        (site.student("owner").await, site.student("member").await, site.student("outsider").await);
    let community = site.community(&owner, "Secret", "PRIVATE").await;
    site.join(community, &owner, &member).await;
    let at = format!("/api/communities/{community}/members");

    site.get(&at, &outsider).await.refused(403, "members_only");
    site.get(&format!("{at}?role=MEMBER"), &outsider).await.refused(403, "members_only");
    let admins = site.get(&format!("{at}?role=admin"), &outsider).await.ok();
    assert_eq!(ids(&admins["data"], "user_id"), [owner.id]);
    let found = site.get(&format!("{at}?q=memb"), &member).await.ok();
    assert_eq!(ids(&found["data"], "user_id"), [member.id]);
    let found = site.get(&format!("{at}?q=%25"), &member).await.ok();
    assert!(ids(&found["data"], "user_id").is_empty(), "a percent sign is a letter");

    // A block hides them from each other, but an admin still has to be able to remove them.
    site.block(&member, &owner).await;
    assert_eq!(ids(&site.get(&at, &member).await.ok()["data"], "user_id"), [member.id]);
    assert_eq!(ids(&site.get(&at, &owner).await.ok()["data"], "user_id"), [owner.id, member.id]);
    site.leaves(&member).await;
    assert_eq!(ids(&site.get(&at, &owner).await.ok()["data"], "user_id"), [owner.id]);
}
