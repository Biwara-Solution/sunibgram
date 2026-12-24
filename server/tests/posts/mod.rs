//! Writing posts, answers, quotes, reposts, polls and 24-hour posts, and what can be done with them.

mod archive_post;
mod count_views;
mod counts;
mod create_post;
mod delete_post;
mod edit_post;
mod media;
mod pin;
mod reply;
mod repost;
mod score_posts;
mod vote;

use crate::support::{Answer, ORIGIN, Person, Site, photo, post_id};
use axum::{
    body::Body,
    extract::Request,
    http::{Method, header},
};
use futures_util::future::join_all;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgPool};
use sunibgram::{
    features::posts::{self, archive_old, delete_old_seen},
    platform::files,
};

pub async fn write(site: &Site, who: &Person, fields: &[(&str, &str)]) -> Answer {
    site.form(Method::POST, "/api/threads", Some(who), fields, &[]).await
}

async fn with_files(site: &Site, who: &Person, fields: &[(&str, &str)], files: &[(&str, &str, &[u8])]) -> Answer {
    site.form(Method::POST, "/api/threads", Some(who), fields, files).await
}

pub async fn reply(site: &Site, who: &Person, to: i64, content: &str) -> Answer {
    write(site, who, &[("content", content), ("parent_id", &to.to_string())]).await
}

pub async fn act(site: &Site, who: &Person, post: i64, action: &str) -> Answer {
    site.post(&format!("/api/threads/{post}/{action}"), who, Value::Null).await
}

pub async fn undo(site: &Site, who: &Person, post: i64, action: &str) -> Answer {
    site.delete(&format!("/api/threads/{post}/{action}"), who).await
}

pub async fn read(site: &Site, who: &Person, post: i64) -> Answer {
    site.get(&format!("/api/threads/{post}"), who).await
}

pub async fn number(site: &Site, sql: &str) -> i64 {
    sqlx::query_scalar(AssertSqlSafe(sql)).fetch_one(site.db()).await.unwrap()
}

pub async fn run(site: &Site, sql: &str) {
    sqlx::raw_sql(AssertSqlSafe(sql)).execute(site.db()).await.unwrap();
}

/// A poll of two choices, and the ids of the choices.
async fn poll(site: &Site, who: &Person) -> (i64, i64, i64) {
    let fields =
        [("poll_question", "?"), ("poll_options", "a"), ("poll_options", "b"), ("poll_duration_seconds", "300")];
    let answer = write(site, who, &fields).await.ok();
    let options = &answer["poll"]["options"];
    (post_id(&answer), options[0]["option_id"].as_i64().unwrap(), options[1]["option_id"].as_i64().unwrap())
}
