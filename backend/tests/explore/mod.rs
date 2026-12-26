mod name_people;
mod search_communities;
mod search_people;
mod search_posts;
mod suggest_people;
mod topics;

use crate::support::{Person, Site, ids};
use axum::http::Method;
use serde_json::{Value, json};
use sqlx::PgPool;

async fn found(site: &Site, path: &str, who: &Person) -> Vec<i64> {
    ids(&site.get(path, who).await.ok()["data"], "userId")
}

async fn followers(site: &Site, who: &Person, count: i32) {
    site.run(&format!("UPDATE users SET follower_count = {count} WHERE user_id = {}", who.id)).await;
}
