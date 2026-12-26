use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn following_counts_each_person_once(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    follow(&site, &ana, &ana).await.refused(400, "follow_self");
    site.post("/api/users/999/follow", &ana, Value::Null).await.refused(404, "user_not_found");
    let answers = join_all((0..5).map(|_| follow(&site, &ana, &bella))).await;
    assert_eq!(answers.iter().filter(|answer| answer.status.is_success()).count(), 1);
    follow(&site, &ana, &bella).await.refused(400, "already_following");
    assert_eq!((followers(&site, &bella).await, following(&site, &ana).await), (1, 1));
    follow(&site, &bella, &ana).await.ok();
    assert_eq!((followers(&site, &ana).await, following(&site, &bella).await), (1, 1));

    let answers = join_all((0..5).map(|_| unfollow(&site, &ana, &bella))).await;
    assert_eq!(answers.iter().filter(|answer| answer.status.is_success()).count(), 1);
    unfollow(&site, &ana, &bella).await.refused(400, "not_following");
    assert_eq!((followers(&site, &bella).await, following(&site, &ana).await), (0, 0));
}

#[sqlx::test(migrations = "./migrations")]
async fn a_private_account_decides_who_follows_it(db: PgPool) {
    let site = Site::new(db).await;
    let owner = site.student("owner").await;
    let asks = site.student("asks").await;
    let also = site.student("also").await;
    let stranger = site.student("stranger").await;
    private(&site, &owner, true).await;
    for _ in 0..2 {
        assert_eq!(follow(&site, &asks, &owner).await.ok()["requested"], true);
    }
    follow(&site, &also, &owner).await.ok();
    assert_eq!((followers(&site, &owner).await, waiting(&site, &owner).await), (0, 2));
    let mine = site.get("/api/follows/me/requested", &asks).await.ok();
    assert_eq!(mine["user_ids"], json!([owner.id]));
    let list = format!("/api/follows/{}/followers", owner.id);
    site.get(&list, &asks).await.refused(403, "account_private");
    site.get(&format!("/api/follows/{}/following", owner.id), &stranger).await.refused(403, "account_private");
    site.get(&list, &owner).await.ok();

    let accept = |who: i64| format!("/api/follows/me/requests/{who}");
    site.post(&accept(stranger.id), &owner, Value::Null).await.refused(404, "request_not_found");
    // Only the owner of the account answers.
    site.post(&accept(asks.id), &stranger, Value::Null).await.refused(404, "request_not_found");
    let path = accept(asks.id);
    let (one, two) = tokio::join!(site.post(&path, &owner, Value::Null), site.post(&path, &owner, Value::Null));
    assert_eq!([one, two].iter().filter(|answer| answer.status.is_success()).count(), 1);
    assert_eq!((followers(&site, &owner).await, waiting(&site, &owner).await), (1, 1));
    assert_eq!(people(&site.get(&list, &asks).await.ok()), [asks.id]);
    follow(&site, &asks, &owner).await.refused(400, "already_following");

    unfollow(&site, &also, &owner).await.ok();
    assert_eq!(waiting(&site, &owner).await, 0, "a request can be taken back");
    follow(&site, &also, &owner).await.ok();
    site.delete(&accept(also.id), &owner).await.ok();
    site.delete(&accept(also.id), &owner).await.refused(404, "request_not_found");
    assert_eq!((followers(&site, &owner).await, waiting(&site, &owner).await), (1, 0));

    follow(&site, &also, &owner).await.ok();
    private(&site, &owner, false).await;
    assert_eq!((followers(&site, &owner).await, waiting(&site, &owner).await), (2, 0));
    assert_eq!(follow(&site, &stranger, &owner).await.ok()["requested"], false);
    assert_eq!(followers(&site, &owner).await, 3);
}
