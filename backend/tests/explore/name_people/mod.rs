use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn people_are_named_by_username_or_whole_email(db: PgPool) {
    let site = Site::new(db).await;
    let viewer = site.student("viewer").await;
    let sari = site.student("sari").await;
    let muted = site.student("sarah").await;
    let blocker = site.student("sasha").await;
    site.post(&format!("/api/users/{}/mute", muted.id), &viewer, Value::Null).await.ok();
    site.block(&blocker, &viewer).await;
    let named = async |query: &str| {
        let answer = site.get(&format!("/api/threads/mention?q={query}"), &viewer).await.ok();
        let data = answer["data"].as_array().unwrap().clone();
        data.iter().map(|one| one["username"].as_str().unwrap().to_owned()).collect::<Vec<_>>()
    };

    assert_eq!(named("%40sa").await, ["sari"]);
    assert_eq!(named("SARI%40binus.ac.id").await, ["sari"]);
    assert!(named("sari%40binus").await.is_empty());
    assert!(named("sarah%40binus.ac.id").await.is_empty());
    assert!(named("").await.is_empty());

    let share = async |query: &str| {
        ids(&site.get(&format!("/api/users/search-share?q={query}"), &viewer).await.ok()["data"], "user_id")
    };
    assert_eq!(share("sa").await, [sari.id]);
    assert!(share("viewer").await.is_empty(), "nobody shares with themselves");
    assert!(share("").await.is_empty());
}
