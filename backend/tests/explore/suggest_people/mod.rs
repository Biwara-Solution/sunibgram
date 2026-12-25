use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn suggestions_start_with_people_that_followed_people_follow(db: PgPool) {
    let site = Site::new(db).await;
    let viewer = site.student("viewer").await;
    let friend = site.student("friend").await;
    let known = site.student("known").await;
    let classmate = site.student("classmate").await;
    let anyone = site.student("anyone").await;
    let muted = site.student("muted").await;
    let blocked = site.student("blocked").await;
    let blocker = site.student("blocker").await;
    let leaving = site.student("leaving").await;
    let _admin = site.admin("boss").await;
    site.follow(&viewer, &friend).await;
    for other in [&known, &muted, &blocked, &blocker, &leaving] {
        site.follow(&friend, other).await;
    }
    site.run(&format!(
        "UPDATE users SET faculty_id = (SELECT min(faculty_id) FROM faculties) WHERE user_id IN ({}, {})",
        viewer.id, classmate.id
    ))
    .await;
    site.post(&format!("/api/users/{}/mute", muted.id), &viewer, Value::Null).await.ok();
    site.block(&viewer, &blocked).await;
    site.block(&blocker, &viewer).await;
    site.leaves(&leaving).await;

    let list = site.get("/api/users/suggested?limit=20", &viewer).await.ok();
    assert_eq!(ids(&list["data"], "userId"), [known.id, classmate.id, anyone.id]);
    assert_eq!(list["data"][0]["mutual_count"], 1);
    assert_eq!(found(&site, "/api/users/suggested?limit=1", &viewer).await, [known.id]);
    assert_eq!(found(&site, "/api/users/suggested/preview", &viewer).await, [known.id, classmate.id, anyone.id]);
    assert_eq!(found(&site, "/api/users/onboarding/suggestions?limit=2", &viewer).await, [known.id, classmate.id]);

    // A search of a new student never holds the student, and never more than 10.
    assert!(found(&site, "/api/users/onboarding/suggestions?q=viewer", &viewer).await.is_empty());
    for number in 0..12 {
        site.student(&format!("pal{number}")).await;
    }
    assert_eq!(found(&site, "/api/users/onboarding/suggestions?q=pal&limit=50", &viewer).await.len(), 10);
}
