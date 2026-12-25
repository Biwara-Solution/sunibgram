use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn lists_filter_and_order_events(db: PgPool) {
    let site = Site::new(db).await;
    let (organiser, viewer, admin) =
        (site.student("organiser").await, site.student("viewer").await, site.admin("boss").await);
    let kemanggisan = campus(&site, "BINUS Kemanggisan").await;
    let senayan = campus(&site, "BINUS Senayan").await;
    let mut made = std::collections::HashMap::new();
    for (title, place, location) in [
        ("later", "All Regions", "Hall"),
        ("soon", "BINUS Kemanggisan", "Room_1"),
        ("running", "BINUS Senayan", "100% fun"),
        ("old", "All Regions", "Roomx1"),
        ("older", "All Regions", "Hall"),
    ] {
        let sent = Sent { title, campus: place, location, ..Sent::default() };
        made.insert(title, id(&make(&site, &organiser, sent).await));
    }
    for (title, start, end) in [("later", 5, 6), ("soon", 1, 2), ("running", -1, 1), ("old", -3, -2), ("older", -9, -8)]
    {
        site.run(&format!(
            "UPDATE events SET start_time = now() + interval '{start} days', end_time = now() + interval '{end} days'
            WHERE title = '{title}'"
        ))
        .await;
    }
    let list = async |query: &str| titles(&site.get(&format!("/api/events{query}"), &viewer).await.ok());

    assert_eq!(list("").await, ["running", "soon", "later", "old", "older"]);
    assert_eq!(list("?when=upcoming").await, ["soon", "later"]);
    assert_eq!(list("?when=now").await, ["running"]);
    assert_eq!(list("?when=past").await, ["old", "older"]);
    site.get("/api/events?when=soon", &viewer).await.refused(400, "invalid_time");
    assert_eq!(list("?q=room_1").await, ["soon"], "_ is a letter");
    assert_eq!(list("?q=%25").await, ["running"], "% is a letter");
    assert_eq!(list(&format!("?campus={kemanggisan}")).await, ["soon", "later", "old", "older"]);
    assert_eq!(list(&format!("?campus={senayan}&when=now")).await, ["running"]);
    let mut pages = Vec::new();
    for page in 1..=3 {
        pages.extend(list(&format!("?limit=2&cursor={page}")).await);
    }
    assert_eq!(pages, ["running", "soon", "later", "old", "older"]);

    site.post(&format!("/api/events/{}/join", made["soon"]), &viewer, Value::Null).await.ok();
    site.post(&format!("/api/events/{}/join", made["later"]), &viewer, Value::Null).await.ok();
    site.run("UPDATE events SET status = 'cancelled' WHERE title = 'soon'").await;
    site.run("UPDATE events SET status = 'pending' WHERE title IN ('old', 'older')").await;
    site.run("UPDATE events SET created_at = now() - interval '1 day' WHERE title = 'older'").await;
    assert_eq!(list("?show=joined").await, ["soon", "later"]);
    assert_eq!(list("").await, ["running", "later"]);
    let mine = titles(&site.get("/api/events?show=mine", &organiser).await.ok());
    assert_eq!(mine, ["running", "later", "old", "older"], "without the cancelled one");
    assert!(list("?show=mine").await.is_empty());
    let own = site.get("/api/events?show=mine&q=later", &organiser).await.ok();
    assert_eq!(own["data"][0]["going_count"], 1);
    let seen = site.get("/api/events?q=later", &viewer).await.ok();
    assert!(seen["data"][0].get("going_count").is_none());

    site.get("/api/events/admin", &viewer).await.refused(403, "admins_only");
    let all = site.get("/api/events/admin", &admin).await.ok();
    assert_eq!(all["meta"]["total"], 5);
    assert_eq!(titles(&all)[..2], ["older", "old"], "what waits is first, the oldest on top");
    let waiting = site.get("/api/events/admin?status=pending&limit=1&page=2", &admin).await.ok();
    assert_eq!((titles(&waiting), &waiting["meta"]["total"]), (vec!["old".to_owned()], &json!(2)));
    assert_eq!(titles(&site.get("/api/events/admin?name=RUNN", &admin).await.ok()), ["running"]);
    assert_eq!(site.get("/api/events/admin?name=organiser", &admin).await.ok()["meta"]["total"], 5);
}
