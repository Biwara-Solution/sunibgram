mod add_post;
mod create_collection;

use crate::support::{Answer, Person, Site, ids};
use serde_json::{Value, json};
use sqlx::PgPool;

async fn make(site: &Site, who: &Person, name: &str) -> Answer {
    site.post("/api/bookmark-collections", who, json!({ "name": name })).await
}

async fn made(site: &Site, who: &Person, name: &str) -> i64 {
    make(site, who, name).await.ok()["collection_id"].as_i64().unwrap()
}

async fn put_in(site: &Site, who: &Person, collection: i64, post: i64) -> Answer {
    site.post(&format!("/api/bookmark-collections/{collection}/threads"), who, json!({ "thread_id": post })).await
}
