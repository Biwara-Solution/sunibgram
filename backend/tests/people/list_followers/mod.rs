use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn lists_of_followers_come_page_by_page_without_the_blocked(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let viewer = site.student("viewer").await;
    let mut fans = Vec::new();
    for name in ["fan1", "fan2", "fan3", "fan4", "fan5"] {
        let fan = site.student(name).await;
        site.follow(&fan, &ana).await;
        fans.push(fan);
    }
    let list = format!("/api/follows/{}/followers", ana.id);
    let mut seen = Vec::new();
    let mut next = Some(String::new());
    while let Some(cursor) = next {
        let answer = site.get(&format!("{list}?limit=2&cursor={cursor}"), &viewer).await.ok();
        seen.extend(people(&answer));
        next = answer["meta"]["next_cursor"].as_str().map(str::to_owned);
        // Someone new on top moves nobody into the next page twice.
        let new = site.student(&format!("new{}", seen.len())).await;
        site.follow(&new, &ana).await;
    }
    let newest_first: Vec<i64> = fans.iter().rev().map(|fan| fan.id).collect();
    assert_eq!(seen, newest_first);
    site.post(&format!("/api/users/{}/block", viewer.id), &fans[0], Value::Null).await.ok();
    let answer = site.get(&list, &viewer).await.ok();
    assert!(!people(&answer).contains(&fans[0].id));
}
