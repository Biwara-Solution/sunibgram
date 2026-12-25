mod save_feed;
mod show_feed;

use crate::support::{Answer, Person, Site, ids};
use futures_util::future::join_all;
use serde_json::{Value, json};
use sqlx::PgPool;

async fn make(site: &Site, who: &Person, name: &str, topics: &[&str], people: &[i64], shared: bool) -> Answer {
    let body = json!({ "name": name, "topics": topics, "people": people, "is_public": shared });
    site.post("/api/feeds", who, body).await
}

async fn made(site: &Site, who: &Person, name: &str, topics: &[&str], people: &[i64], shared: bool) -> i64 {
    make(site, who, name, topics, people, shared).await.ok()["id"].as_i64().unwrap()
}

/// Every post of a feed, one page after the other.
async fn posts(site: &Site, feed: i64, who: &Person) -> Vec<i64> {
    let at = format!("/api/feeds/{feed}/threads?limit=1");
    let mut page = site.get(&at, who).await.ok();
    let mut found = ids(&page["data"], "id");
    while let Some(next) = page["meta"]["next_cursor"].as_str().map(str::to_owned) {
        page = site.get(&format!("{at}&cursor={next}"), who).await.ok();
        found.extend(ids(&page["data"], "id"));
    }
    found
}
