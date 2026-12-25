use super::rules::{check_status, check_type};
use crate::{
    app::App,
    features::admin::paged::Paged,
    platform::{
        db::like,
        error::Result,
        http::{Page, Query},
        text,
    },
};
use axum::{Json, extract::State};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(sqlx::FromRow)]
struct Found {
    id: Uuid,
    #[sqlx(rename = "type")]
    kind: String,
    body: String,
    status: String,
    user_id: i64,
    username: String,
    images: Vec<String>,
    created_at: DateTime<Utc>,
}

#[derive(Serialize)]
struct Author {
    user_id: i64,
    username: String,
}

#[derive(Serialize)]
pub(super) struct Feedback {
    id: Uuid,
    #[serde(rename = "type")]
    kind: String,
    body: String,
    status: String,
    images: Vec<String>,
    author: Author,
    created_at: String,
}

#[derive(Deserialize)]
pub(super) struct Asked {
    #[serde(default, rename = "type")]
    kind: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    q: String,
}

/// $1 is the type, $2 the status, $3 the words and $4 the pattern of the words. Empty means all.
macro_rules! asked {
    () => {
        "FROM feedbacks f JOIN users u ON u.user_id = f.user_id
        WHERE ($1 = '' OR f.type = $1) AND ($2 = '' OR f.status = $2)
            AND ($3 = '' OR f.body ILIKE $4 OR u.user_name ILIKE $4)"
    };
}

/// What is still open comes first, from the oldest.
pub(super) async fn all(
    State(app): State<App>,
    Query(asked): Query<Asked>,
    page: Page,
) -> Result<Json<Paged<Feedback>>> {
    if !asked.kind.is_empty() {
        check_type(&asked.kind)?;
    }
    if !asked.status.is_empty() {
        check_status(&asked.status)?;
    }
    let words = asked.q.trim();
    let pattern = like(words);
    let total = sqlx::query_scalar::<_, i64>(concat!("SELECT count(*) ", asked!()))
        .bind(&asked.kind)
        .bind(&asked.status)
        .bind(words)
        .bind(&pattern)
        .persistent(false)
        .fetch_one(&app.read);
    let rows = sqlx::query_as::<_, Found>(concat!(
        "SELECT f.id, f.type, f.body, f.status, f.user_id, u.user_name AS username, f.created_at,
            ARRAY(SELECT m.object_name FROM feedback_media m WHERE m.feedback_id = f.id ORDER BY m.media_id) AS images ",
        asked!(),
        " ORDER BY f.status <> 'open', CASE WHEN f.status = 'open' THEN f.created_at END, f.created_at DESC, f.id
        LIMIT $5 OFFSET $6"
    ))
    .bind(&asked.kind)
    .bind(&asked.status)
    .bind(words)
    .bind(&pattern)
    .bind(page.limit)
    .bind(page.offset())
    .persistent(false)
    .fetch_all(&app.read);
    let (total, rows) = tokio::try_join!(total, rows)?;
    let data = rows
        .into_iter()
        .map(|row| Feedback {
            id: row.id,
            kind: row.kind,
            body: row.body,
            status: row.status,
            images: row.images.iter().map(|name| app.files.url(name)).collect(),
            author: Author { user_id: row.user_id, username: row.username },
            created_at: text::time(row.created_at),
        })
        .collect();
    Ok(Json(Paged::new(data, total, &page)))
}
