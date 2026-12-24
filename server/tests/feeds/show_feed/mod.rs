use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_topic_matches_whole_words(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, author) = (site.student("owner").await, site.student("author").await);
    let cpp = site.write_post(&author, "I like C++, really").await;
    let dotted = site.write_post(&author, "see a.b today").await;
    let tagged = site.write_post(&author, "#lab").await;
    for content in ["c is not it", "axb neither", "a label", "xc++", "a.bc"] {
        site.write_post(&author, content).await;
    }
    let feed = made(&site, &owner, "Words", &["c++", "A.B", "#lab"], &[], false).await;
    assert_eq!(posts(&site, feed, &owner).await, [tagged, dotted, cpp]);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_feed_holds_the_posts_of_its_people_and_topics(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, chosen, topical) =
        (site.student("owner").await, site.student("chosen").await, site.student("topical").await);
    let (blocked, leaving) = (site.student("blocked").await, site.student("leaving").await);
    let by_chosen = site.write_post(&chosen, "anything").await;
    let by_topic = site.write_post(&topical, "exam week").await;
    site.write_post(&topical, "nothing of it").await;
    site.write_post(&blocked, "exam too").await;
    site.write_post(&leaving, "exam also").await;
    site.block(&blocked, &owner).await;

    let people = [chosen.id, chosen.id, blocked.id, leaving.id, 999_999_999];
    let feed = made(&site, &owner, "Mine", &["exam"], &people, false).await;
    site.leaves(&leaving).await;
    assert_eq!(posts(&site, feed, &owner).await, [by_topic, by_chosen]);
    let shown = site.get(&format!("/api/feeds/{feed}"), &owner).await.ok();
    assert_eq!(shown["people_count"], 1);
    assert_eq!(ids(&shown["people"], "user_id"), [chosen.id]);

    // A feed whose only person left shows nothing, not everything.
    let empty = made(&site, &owner, "Empty", &[], &[chosen.id], false).await;
    site.leaves(&chosen).await;
    assert!(posts(&site, empty, &owner).await.is_empty());
}
