use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn topics_are_those_of_a_day_and_of_a_week_when_the_day_is_quiet(db: PgPool) {
    let site = Site::new(db).await;
    let (one, two, hidden) = (site.student("one").await, site.student("two").await, site.student("hidden").await);
    let secret = site.community(&one, "Secret", "PRIVATE").await;
    site.join(secret, &one, &two).await;
    for who in [&one, &two] {
        site.write_post(who, "#exam #food").await;
        let path = format!("/api/communities/{secret}/threads");
        site.form(Method::POST, &path, Some(who), &[("content", "#secret")], &[]).await.ok();
    }
    site.write_post(&one, "#alone").await;
    site.run(&format!("UPDATE users SET is_private = true WHERE user_id = {}", hidden.id)).await;
    site.write_post(&one, "#private").await;
    site.write_post(&hidden, "#private").await;
    let old = [site.write_post(&one, "#old").await, site.write_post(&two, "#old").await];
    site.run(&format!(
        "UPDATE threads SET created_at = now() - interval '3 days' WHERE thread_id IN ({}, {})",
        old[0], old[1]
    ))
    .await;
    let topics = async || {
        site.app.cache.forget(&["topics"]).await;
        let answer = site.get("/api/hashtags/topics", &one).await.ok();
        let names: Vec<String> =
            answer["data"].as_array().unwrap().iter().map(|topic| topic["name"].as_str().unwrap().into()).collect();
        (answer["days"].as_i64().unwrap(), names)
    };

    // Two topics today are too few.
    assert_eq!(topics().await, (7, vec!["exam".to_owned(), "food".to_owned(), "old".to_owned()]));
    site.write_post(&one, "#third").await;
    site.write_post(&two, "#third").await;
    assert_eq!(topics().await, (1, vec!["exam".to_owned(), "food".to_owned(), "third".to_owned()]));
}
