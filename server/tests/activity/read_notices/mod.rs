use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn the_unread_number_stops_at_100_and_a_notice_is_removed_by_its_owner(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    run(
        &site,
        &format!(
            "INSERT INTO threads (thread_id, user_id, content) SELECT i, {1}, 'x' FROM generate_series(1001, 1105) i;
        INSERT INTO notifications (type, sender_user_id, recipient_user_id, reference_id, created_at)
            SELECT 'quote', {1}, {0}, i, now() - (i % 7) * interval '1 second' FROM generate_series(1001, 1105) i;
        UPDATE user_settings SET activity_read_at = now() - interval '1 minute'",
            ana.id, bella.id
        ),
    )
    .await;
    assert_eq!(unread(&site, &ana).await, 100);
    let mut all = Vec::new();
    let mut query = "limit=20".to_owned();
    loop {
        let page = site.get(&format!("/api/notifications?{query}"), &ana).await.ok();
        all.extend(page["data"].as_array().unwrap().iter().map(|notice| notice["id"].as_i64().unwrap()));
        let Some(cursor) = page["meta"]["next_cursor"].as_str() else { break };
        query = format!("limit=20&cursor={cursor}");
    }
    all.sort();
    all.dedup();
    assert_eq!(all.len(), 105);

    let first = site.get("/api/notifications", &ana).await.ok();
    assert_eq!(first["data"][0]["is_new"], true);
    let since = first["meta"]["new_since"].as_i64().unwrap();
    site.send(Method::POST, "/api/notifications/read", Some(&ana.token), None, None).await.ok();
    assert_eq!(unread(&site, &ana).await, 0);
    assert_eq!(notices(&site, &ana, "").await[0]["is_new"], false);
    // The rows keep their mark for the rest of the visit.
    assert_eq!(notices(&site, &ana, &format!("new_since={since}")).await[0]["is_new"], true);

    let path = format!("/api/notifications/{}", all[0]);
    site.delete(&path, &bella).await.refused(404, "notice_not_found");
    site.delete(&path, &ana).await.ok();
    site.delete(&path, &ana).await.refused(404, "notice_not_found");
}
