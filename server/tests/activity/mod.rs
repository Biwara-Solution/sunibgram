//! Notices: who gets one, how they are grouped and counted, and when they go.

mod delete_old_notices;
mod read_notices;
mod remind_of_events;
mod tell;

use crate::{
    posts::{act, number, reply, run, undo, write},
    support::{Person, Site, post_id},
};
use axum::http::Method;
use futures_util::future::join_all;
use serde_json::{Value, json};
use sqlx::PgPool;
use sunibgram::features::activity::{self, kind::Kind};

async fn notices(site: &Site, who: &Person, query: &str) -> Vec<Value> {
    site.settled().await;
    let list = site.get(&format!("/api/notifications?{query}"), who).await.ok();
    list["data"].as_array().unwrap().clone()
}

fn kinds(notices: &[Value]) -> Vec<&str> {
    notices.iter().map(|notice| notice["type"].as_str().unwrap()).collect()
}

async fn unread(site: &Site, who: &Person) -> i64 {
    site.settled().await;
    site.get("/api/notifications/new-count", who).await.ok()["count"].as_i64().unwrap()
}
