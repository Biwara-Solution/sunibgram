//! Every list of posts: what is in it, what must not be, and that the pages give each post once.

mod count_new;
mod faculty;
mod following;
mod for_you;
mod fresh;
mod pages;
mod search;
mod who_sees_what;

use crate::{
    posts::{act, number, read, reply, run, undo, write},
    support::{Person, Site, post_id},
};
use serde_json::{Value, json};
use sqlx::PgPool;

fn ids(list: &Value) -> Vec<i64> {
    list["data"].as_array().unwrap().iter().map(|post| post["id"].as_i64().unwrap()).collect()
}

async fn list(site: &Site, who: &Person, path: &str) -> Vec<i64> {
    ids(&site.get(path, who).await.ok())
}

/// All pages of a list, one after the other.
async fn pages(site: &Site, who: &Person, path: &str, limit: usize) -> Vec<i64> {
    let join = if path.contains('?') { '&' } else { '?' };
    let first = format!("{path}{join}limit={limit}");
    let mut next = first.clone();
    let mut all = Vec::new();
    for _ in 0..50 {
        let page = site.get(&next, who).await.ok();
        all.extend(ids(&page));
        let Some(cursor) = page["meta"]["next_cursor"].as_str() else { return all };
        next = format!("{first}&cursor={cursor}");
    }
    panic!("{path} never ends: {all:?}");
}

async fn hide_from_each_other(site: &Site, how: &str, viewer: &Person, author: &Person) {
    match how {
        "private" => {
            site.put("/api/user-settings/me", author, json!({ "is_private": true })).await.ok();
        }
        "blocks" => {
            site.post(&format!("/api/users/{}/block", author.id), viewer, Value::Null).await.ok();
        }
        "blocked" => {
            site.post(&format!("/api/users/{}/block", viewer.id), author, Value::Null).await.ok();
        }
        "muted" => {
            site.post(&format!("/api/users/{}/mute", author.id), viewer, Value::Null).await.ok();
        }
        _ => run(site, &format!("UPDATE users SET delete_after = 'infinity' WHERE user_id = {}", author.id)).await,
    }
}
