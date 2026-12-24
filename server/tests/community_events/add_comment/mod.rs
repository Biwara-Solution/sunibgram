use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_mention_tells_only_people_who_may_see_the_event(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, guest, second, member, _outsider) = (
        site.student("owner").await,
        site.student("guest").await,
        site.student("second").await,
        site.student("member").await,
        site.student("outsider").await,
    );
    let community = site.community(&owner, "Chess", "PUBLIC").await;
    site.join(community, &owner, &member).await;
    let event = make(&site, community, &owner, &[guest.id, second.id]).await;

    comment(&site, event, &guest, "@member @outsider @owner @second look").await.ok();
    assert_eq!(told(&site, "community_event_mention", event).await, [owner.id, second.id]);
    site.run("DELETE FROM notifications").await;

    comment(&site, event, &guest, "@all come").await.ok();
    assert!(told(&site, "community_event_mention", event).await.is_empty(), "only an admin calls everyone");
    comment(&site, event, &owner, "@all come").await.ok();
    assert_eq!(told(&site, "community_event_mention", event).await, [guest.id, second.id]);
}

#[sqlx::test(migrations = "./migrations")]
async fn comments_are_counted_and_a_deleted_one_is_unpinned(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, guest, other) = (site.student("owner").await, site.student("guest").await, site.student("other").await);
    let community = site.community(&owner, "Chess", "PUBLIC").await;
    let event = make(&site, community, &owner, &[guest.id, other.id]).await;
    let elsewhere = make(&site, community, &owner, &[]).await;
    let at = format!("/api/community-events/{event}");

    comment(&site, event, &guest, "  ").await.refused(400, "comment_required");
    comment(&site, event, &guest, &"a".repeat(2001)).await.refused(400, "comment_too_long");
    let first = comment(&site, event, &guest, "I come").await.ok()["id"].as_i64().unwrap();
    let second = comment(&site, event, &other, "me too").await.ok()["id"].as_i64().unwrap();
    let one = format!("{at}/comments/{first}");

    let page = site.get(&format!("{at}/comments?limit=1"), &guest).await.ok();
    assert_eq!(ids(&page["data"], "id"), [second]);
    let next = page["meta"]["next_cursor"].as_str().unwrap();
    let rest = site.get(&format!("{at}/comments?limit=1&cursor={next}"), &guest).await.ok();
    assert_eq!(ids(&rest["data"], "id"), [first]);

    site.put(&one, &other, json!({ "content": "not mine" })).await.refused(403, "not_yours");
    site.put(&one, &owner, json!({ "content": "not mine" })).await.refused(403, "not_yours");
    site.delete(&one, &other).await.refused(403, "not_yours");
    assert_eq!(site.put(&one, &guest, json!({ "content": "I will come" })).await.ok()["content"], "I will come");
    site.post(&format!("{one}/pin"), &guest, Value::Null).await.refused(403, "community_admins_only");
    site.post(&format!("/api/community-events/{elsewhere}/comments/{first}/pin"), &owner, Value::Null)
        .await
        .refused(404, "comment_not_found");
    site.post(&format!("{one}/pin"), &owner, Value::Null).await.ok();
    let shown = site.get(&at, &guest).await.ok();
    assert_eq!((&shown["pinned_comment"]["id"], &shown["comment_count"]), (&json!(first), &json!(2)));
    site.delete(&format!("{one}/pin"), &guest).await.refused(403, "community_admins_only");

    site.delete(&one, &guest).await.ok();
    site.delete(&one, &guest).await.refused(404, "comment_not_found");
    let shown = site.get(&at, &guest).await.ok();
    assert_eq!((&shown["pinned_comment"], &shown["comment_count"]), (&Value::Null, &json!(1)));
    site.delete(&format!("{at}/comments/{second}"), &owner).await.ok();
    assert_eq!(site.get(&at, &guest).await.ok()["comment_count"], 0);
}
