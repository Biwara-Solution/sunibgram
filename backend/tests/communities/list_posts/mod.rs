use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn posts_of_a_private_community_are_for_its_members(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, member, outsider) =
        (site.student("owner").await, site.student("member").await, site.student("outsider").await);
    let community = site.community(&owner, "Secret", "PRIVATE").await;
    site.join(community, &owner, &member).await;
    let thread = write_in(&site, community, &owner, "between us").await;
    let at = format!("/api/communities/{community}/threads");

    assert_eq!(ids(&site.get(&at, &member).await.ok()["data"], "id"), [thread]);
    site.get(&at, &outsider).await.refused(403, "members_only");
    site.get(&format!("{at}/media"), &outsider).await.refused(403, "members_only");
    site.get(&format!("/api/threads/{thread}/chain"), &outsider).await.refused(403, "post_hidden");
    assert!(!site.get(&format!("/api/threads/{thread}"), &outsider).await.status.is_success());
    site.form(Method::POST, &at, Some(&outsider), &[("content", "let me in")], &[]).await.refused(403, "members_only");

    site.delete(&format!("/api/communities/{community}/members/{}", member.id), &owner).await.ok();
    site.get(&at, &member).await.refused(403, "members_only");
    assert!(!site.get(&format!("/api/threads/{thread}"), &member).await.status.is_success());
}

#[sqlx::test(migrations = "./migrations")]
async fn posts_of_a_removed_member_stay_until_an_admin_takes_them_out(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, member) = (site.student("owner").await, site.student("member").await);
    for (name, visibility) in [("Open", "PUBLIC"), ("Secret", "PRIVATE")] {
        let community = site.community(&owner, name, visibility).await;
        site.join(community, &owner, &member).await;
        let thread = write_in(&site, community, &member, "mine").await;
        let at = format!("/api/communities/{community}");
        site.delete(&format!("{at}/members/{}", member.id), &owner).await.ok();
        assert_eq!(ids(&site.get(&format!("{at}/threads"), &owner).await.ok()["data"], "id"), [thread]);
        site.delete(&format!("{at}/threads/{thread}"), &owner).await.ok();
        assert!(ids(&site.get(&format!("{at}/threads"), &owner).await.ok()["data"], "id").is_empty());
        // It stays on the profile only when everyone could read it before.
        let left = site.number(&format!("SELECT count(*) FROM threads WHERE thread_id = {thread}")).await;
        assert_eq!(left, i64::from(visibility == "PUBLIC"), "{visibility}");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn the_pinned_post_is_first_and_shown_once(db: PgPool) {
    let site = Site::new(db).await;
    let owner = site.student("owner").await;
    let community = site.community(&owner, "Chess", "PUBLIC").await;
    let elsewhere = site.community(&owner, "Go", "PUBLIC").await;
    let mut posts = Vec::new();
    for content in ["a", "b", "c"] {
        posts.push(write_in(&site, community, &owner, content).await);
    }
    let other = write_in(&site, elsewhere, &owner, "other").await;
    let at = format!("/api/communities/{community}/threads");

    site.post(&format!("{at}/{other}/pin"), &owner, Value::Null).await.refused(400, "not_in_community");
    site.delete(&format!("{at}/{}/unpin", posts[0]), &owner).await.refused(400, "not_pinned");
    site.post(&format!("{at}/{}/pin", posts[0]), &owner, Value::Null).await.ok();
    site.post(&format!("{at}/{}/pin", posts[0]), &owner, Value::Null).await.refused(400, "already_pinned");

    let mut page = site.get(&format!("{at}?limit=1"), &owner).await.ok();
    assert_eq!(page["data"][0]["pinned_by_admin"], true);
    let mut seen = ids(&page["data"], "id");
    while let Some(next) = page["meta"]["next_cursor"].as_str().map(str::to_owned) {
        page = site.get(&format!("{at}?limit=1&cursor={next}"), &owner).await.ok();
        seen.extend(ids(&page["data"], "id"));
    }
    assert_eq!(seen, [posts[0], posts[2], posts[1]]);

    site.delete(&format!("{at}/{}/unpin", posts[0]), &owner).await.ok();
    let page = site.get(&at, &owner).await.ok();
    assert_eq!(ids(&page["data"], "id"), [posts[2], posts[1], posts[0]]);
}
