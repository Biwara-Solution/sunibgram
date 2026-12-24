use serde_json::{Value, json};
use sqlx::PgPool;

use crate::site::{Person, Site, ids};

/// Today in Jakarta.
const TODAY: &str = "(now() AT TIME ZONE 'Asia/Jakarta')::date";

async fn counting_began(site: &Site, days_ago: i64) {
    site.run(&format!(
        "UPDATE _sqlx_migrations SET installed_on = now() - interval '{days_ago} days' WHERE version = 1"
    ))
    .await;
}

/// Views of a post on the day this many days before today.
async fn viewed(site: &Site, post: i64, author: &Person, days_ago: i64, place: &str, views: i64) {
    site.run(&format!(
        "INSERT INTO post_views (thread_id, day, place, author_id, views)
        VALUES ({post}, {TODAY} - {days_ago}, '{place}', {}, {views})",
        author.id
    ))
    .await;
}

#[sqlx::test(migrations = "./migrations")]
async fn a_period_is_today_and_the_days_before_in_jakarta(db: PgPool) {
    let site = Site::new(db).await;
    let (author, fan, other) = (site.student("author").await, site.student("fan").await, site.student("other").await);
    counting_began(&site, 200).await;
    let posts =
        [site.write_post(&author, "a").await, site.write_post(&author, "b").await, site.write_post(&author, "c").await];
    let fourth = site.write_post(&author, "d").await;
    viewed(&site, posts[0], &author, 0, "for_you", 1).await;
    viewed(&site, posts[0], &author, 6, "search", 2).await;
    viewed(&site, posts[1], &author, 1, "for_you", 5).await;
    viewed(&site, posts[2], &author, 2, "profile", 4).await;
    viewed(&site, fourth, &author, 3, "other", 1).await;
    // The seven days before these, and one day before those.
    viewed(&site, posts[0], &author, 7, "for_you", 7).await;
    viewed(&site, posts[0], &author, 13, "for_you", 2).await;
    viewed(&site, posts[0], &author, 14, "for_you", 100).await;
    for who in [&fan, &other, &author] {
        site.post(&format!("/api/threads/{}/like", posts[0]), who, Value::Null).await.ok();
    }
    site.follow(&fan, &author).await;
    site.follow(&other, &author).await;
    // A minute before the first midnight of the period, and a minute after it.
    let midnight = format!("(({TODAY} - 6)::timestamp AT TIME ZONE 'Asia/Jakarta')");
    for (who, side) in [(&fan, "+"), (&other, "-")] {
        site.run(&format!(
            "UPDATE follows SET created_at = {midnight} {side} interval '1 minute' WHERE follower_id = {}",
            who.id
        ))
        .await;
    }

    let week = site.get("/api/insights?days=7", &author).await.ok();
    assert_eq!((&week["views"], &week["views_before"]), (&json!(13), &json!(9)));
    assert_eq!(week["places"], json!({ "for_you": 6, "search": 2, "profile": 4, "other": 1 }));
    assert_eq!(ids(&week["most_viewed"], "id"), [posts[1], posts[2], posts[0]]);
    assert_eq!((&week["likes"], &week["new_followers"]), (&json!(2), &json!(1)));
    assert_eq!(week["counted_since"], Value::Null);
    assert_eq!(week["has_posts"], true);
    assert_eq!(site.get("/api/insights", &author).await.ok()["views"], 122);
    site.get("/api/insights?days=8", &author).await.refused(400, "bad_request");

    let none = site.get("/api/insights", &fan).await.ok();
    assert_eq!((&none["has_posts"], &none["views"], &none["most_viewed"]), (&json!(false), &json!(0), &json!([])));
}

#[sqlx::test(migrations = "./migrations")]
async fn a_period_before_counting_began_says_so(db: PgPool) {
    let site = Site::new(db).await;
    let (author, other) = (site.student("author").await, site.student("other").await);
    let post = site.write_post(&author, "a").await;
    let week = async || site.get("/api/insights?days=7", &author).await.ok();

    // Counting began today, in the middle of the days before, and long ago.
    let today = week().await;
    assert!(today["counted_since"].is_string() && today["views_before"].is_null(), "{today}");
    counting_began(&site, 10).await;
    let middle = week().await;
    assert!(middle["counted_since"].is_null() && middle["views_before"].is_null(), "{middle}");
    counting_began(&site, 20).await;
    assert_eq!(week().await["views_before"], 0);

    let at = format!("/api/insights/posts/{post}");
    viewed(&site, post, &author, 0, "for_you", 3).await;
    viewed(&site, post, &author, 40, "search", 10).await;
    site.run("UPDATE threads SET profile_visits = 2, follows_from = 1").await;
    let shown = site.get(&at, &author).await.ok();
    assert_eq!(shown, json!({ "views": 13, "profile_visits": 2, "follows": 1, "counted_since": null }));
    site.run("UPDATE threads SET created_at = now() - interval '30 days'").await;
    assert!(site.get(&at, &author).await.ok()["counted_since"].is_string(), "older than counting");
    site.get(&at, &other).await.refused(403, "not_your_post");
    site.get("/api/insights/posts/999999999", &author).await.refused(404, "post_not_found");
}
