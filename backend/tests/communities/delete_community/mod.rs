use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_deleted_community_takes_everything_and_queues_its_files(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, member) = (site.student("owner").await, site.student("member").await);
    let category = category(&site).await;
    let picture = photo();
    let fields = [("name", "Chess"), ("category_id", category.as_str()), ("rules", "Be kind")];
    let made =
        site.form(Method::POST, "/api/communities", Some(&owner), &fields, &[("banner", "b.png", &picture)]).await.ok();
    let community = made["community_id"].as_i64().unwrap();
    let at = format!("/api/communities/{community}");
    site.join(community, &owner, &member).await;
    site.form(
        Method::POST,
        &format!("{at}/threads"),
        Some(&member),
        &[("content", "a board")],
        &[("files", "board.png", &picture)],
    )
    .await
    .ok();
    let event = [("title", "Match"), ("start_time", "2030-01-01 10:00"), ("end_time", "2030-01-01 11:00")];
    site.form(Method::POST, &format!("{at}/community-events"), Some(&owner), &event, &[("banner", "e.png", &picture)])
        .await
        .ok();
    assert!(!site.stored.names().is_empty());

    site.delete(&at, &owner).await.ok();
    site.get(&at, &member).await.refused(404, "community_not_found");
    for table in ["communities", "community_members", "community_rules", "community_events", "threads"] {
        assert_eq!(site.number(&format!("SELECT count(*) FROM {table}")).await, 0, "{table}");
    }
    let written = format!(
        "SELECT count(*) FROM deletions WHERE kind = 'community' AND name = 'Chess' AND actor_user_id = {}",
        owner.id
    );
    assert_eq!(site.number(&written).await, 1);
    assert_eq!(site.number("SELECT count(*) FROM deleted_files").await, 3, "two banners and a photo");
    sunibgram::platform::files::delete_waiting(site.app.clone()).await.unwrap();
    assert!(site.stored.names().is_empty(), "{:?}", site.stored.names());
}
