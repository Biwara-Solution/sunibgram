mod list_feedback;
mod report_crash;
mod send_feedback;

use crate::support::{Answer, Person, Site, photo};
use axum::http::Method;
use serde_json::{Value, json};
use sqlx::PgPool;

async fn send(site: &Site, who: &Person, kind: &str, body: &str, files: &[(&str, &str, &[u8])]) -> Answer {
    site.form(Method::POST, "/api/feedback", Some(who), &[("type", kind), ("body", body)], files).await
}

fn bodies(list: &Value) -> Vec<String> {
    list["data"].as_array().unwrap().iter().map(|one| one["body"].as_str().unwrap().to_owned()).collect()
}
