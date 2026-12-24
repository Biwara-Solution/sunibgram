use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn what_comes_next_is_first_then_what_ended(db: PgPool) {
    let site = Site::new(db).await;
    let owner = site.student("owner").await;
    let community = site.community(&owner, "Chess", "PUBLIC").await;
    let path = format!("/api/communities/{community}/community-events");
    let mut made = Vec::new();
    for year in ["2020", "2031", "2021", "2030"] {
        let times = (format!("{year}-01-01 10:00"), format!("{year}-01-01 11:00"));
        let times = (times.0.as_str(), times.1.as_str());
        let event = send_event(&site, Method::POST, &path, &owner, times, None, &[]).await.ok();
        made.push(event["id"].as_i64().unwrap());
    }
    let want = [made[3], made[1], made[2], made[0]];
    assert_eq!(listed(&site, community, &owner).await, want);
    let mut seen = Vec::new();
    for page in 1..=3 {
        let list = site.get(&format!("{path}?limit=2&cursor={page}"), &owner).await.ok();
        seen.extend(ids(&list["data"], "id"));
    }
    assert_eq!(seen, want);

    site.delete(&format!("/api/community-events/{}", made[0]), &owner).await.ok();
    assert_eq!(site.number("SELECT count(*) FROM deletions WHERE kind = 'community_event'").await, 1);
    assert_eq!(listed(&site, community, &owner).await, want[..3]);
}
