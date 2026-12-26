use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_search_ranks_the_exact_name_followed_people_and_beginnings(db: PgPool) {
    let site = Site::new(db).await;
    let viewer = site.student("viewer").await;
    let exact = site.student("rin").await;
    let followed = site.student("karin").await;
    let start = site.student("rinaldi").await;
    let small = site.student("marina").await;
    let big = site.student("sabrina").await;
    let blocker = site.student("rina").await;
    let blocked = site.student("rinto").await;
    let leaving = site.student("rino").await;
    let _admin = site.admin("rinadmin").await;
    site.follow(&viewer, &followed).await;
    site.follow(&followed, &start).await;
    site.follow(&small, &viewer).await;
    followers(&site, &big, 50).await;
    site.block(&blocker, &viewer).await;
    site.block(&viewer, &blocked).await;
    site.leaves(&leaving).await;

    let want = [exact.id, followed.id, start.id, big.id, small.id];
    assert_eq!(found(&site, "/api/explore/people?q=%40rin", &viewer).await, want);
    let mut pages = Vec::new();
    for page in 1..=3 {
        pages.extend(found(&site, &format!("/api/explore/people?q=rin&limit=2&cursor={page}"), &viewer).await);
    }
    assert_eq!(pages, want);

    let all = site.get("/api/explore/people?q=rin", &viewer).await.ok();
    let person = |id| all["data"].as_array().unwrap().iter().find(|one| one["userId"] == id).unwrap().clone();
    assert_eq!(person(small.id)["follows_you"], true);
    assert_eq!(person(followed.id)["is_following"], true);
    assert_eq!(person(followed.id)["follows_you"], false);
    assert_eq!(person(start.id)["mutual_count"], 1);

    site.get("/api/explore/people?q=%40", &viewer).await.refused(400, "query_required");

    // A block empties the copy of the list at once.
    site.block(&viewer, &big).await;
    assert_eq!(found(&site, "/api/explore/people?q=rin", &viewer).await, [exact.id, followed.id, start.id, small.id]);
}

#[sqlx::test(migrations = "./migrations")]
async fn wildcards_in_a_search_are_letters(db: PgPool) {
    let site = Site::new(db).await;
    let viewer = site.student("viewer").await;
    let underscore = site.student("a_b").await;
    let _other = site.student("axb").await;
    assert_eq!(found(&site, "/api/explore/people?q=a_b", &viewer).await, [underscore.id]);
    assert!(found(&site, "/api/explore/people?q=%25", &viewer).await.is_empty());
}
