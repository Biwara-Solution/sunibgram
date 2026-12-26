//! Following, private accounts, blocks, mutes, profiles, usernames and settings.

mod block;
mod edit_profile;
mod follow;
mod list_followers;
mod mute;
mod onboarding;
mod settings;
mod show_profile;

use crate::support::{Person, Site, photo};
use axum::http::Method;
use futures_util::future::join_all;
use serde_json::{Value, json};
use sqlx::PgPool;

async fn number(site: &Site, sql: &'static str, id: i64) -> i64 {
    sqlx::query_scalar(sql).bind(id).fetch_one(site.db()).await.unwrap()
}

async fn followers(site: &Site, who: &Person) -> i64 {
    number(site, "SELECT follower_count::bigint FROM users WHERE user_id = $1", who.id).await
}

async fn following(site: &Site, who: &Person) -> i64 {
    number(site, "SELECT following_count::bigint FROM users WHERE user_id = $1", who.id).await
}

async fn waiting(site: &Site, who: &Person) -> i64 {
    number(site, "SELECT count(*) FROM follow_requests WHERE target_id = $1", who.id).await
}

/// The ids in a list of people.
fn people(answer: &Value) -> Vec<i64> {
    answer["data"].as_array().unwrap().iter().map(|person| person["user_id"].as_i64().unwrap()).collect()
}

async fn follow(site: &Site, who: &Person, whom: &Person) -> crate::support::Answer {
    site.post(&format!("/api/users/{}/follow", whom.id), who, Value::Null).await
}

async fn unfollow(site: &Site, who: &Person, whom: &Person) -> crate::support::Answer {
    site.delete(&format!("/api/users/{}/unfollow", whom.id), who).await
}

async fn private(site: &Site, who: &Person, is_private: bool) {
    site.put("/api/user-settings/me", who, json!({ "is_private": is_private })).await.ok();
}

async fn profile(site: &Site, who: &Person, of: &Person) -> crate::support::Answer {
    site.get(&format!("/api/profile/{}", of.id), who).await
}

async fn change(
    site: &Site,
    who: &Person,
    fields: &[(&str, &str)],
    files: &[(&str, &str, &[u8])],
) -> crate::support::Answer {
    site.form(Method::PUT, "/api/profile/me", Some(who), fields, files).await
}
