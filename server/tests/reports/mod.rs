mod answer_report;
mod list_reports;
mod send_report;

use crate::support::{Answer, Person, Site};
use serde_json::{Value, json};
use sqlx::PgPool;

async fn violation(site: &Site, name: &str) -> String {
    let id: uuid::Uuid =
        sqlx::query_scalar("SELECT id FROM violations WHERE name = $1").bind(name).fetch_one(site.db()).await.unwrap();
    id.to_string()
}

async fn report(site: &Site, who: &Person, field: &str, about: i64, explanation: &str) -> Answer {
    let spam = violation(site, "Spam").await;
    let body = json!({ field: about, "violation_id": spam, "explanation": explanation });
    site.post("/api/reports", who, body).await
}

async fn list(site: &Site, admin: &Person, query: &str) -> Value {
    site.get(&format!("/api/reports{query}"), admin).await.ok()
}

fn explanations(list: &Value) -> Vec<String> {
    list["data"].as_array().unwrap().iter().map(|one| one["explanation"].as_str().unwrap().to_owned()).collect()
}

async fn status(site: &Site, admin: &Person, id: &str, status: &str) -> Answer {
    site.put(&format!("/api/reports/{id}/status"), admin, json!({ "status": status })).await
}

fn id_of(list: &Value, explanation: &str) -> String {
    let found = list["data"].as_array().unwrap().iter().find(|one| one["explanation"] == explanation);
    found.unwrap()["id"].as_str().unwrap().to_owned()
}
