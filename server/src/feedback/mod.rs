//! Bugs and requests. Everyone can send them, only admins read them. Also the crashes of the website.

use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    middleware::from_fn_with_state,
    routing::{get, patch, post},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    admin::Paged,
    app::App,
    core::{
        db::like,
        error::{Error, Result, invalid, not_found},
        files::{Place, check_image},
        http::{Form, Json as Body, Me, Page, Path, Query, admins_only},
        limits::Limit,
        text,
    },
};

const BODY_MOST: usize = 5000;
const PHOTOS_MOST: usize = 4;
const CRASHES: Limit = Limit::new("crash", 20, 60 * 60);

pub fn routes(app: &App) -> Router<App> {
    let admin = Router::new()
        .route("/feedback", get(all))
        .route("/feedback/{id}/status", patch(set_status))
        .route_layer(from_fn_with_state(app.clone(), admins_only));
    admin.route("/feedback", post(send)).route("/feedback/crash", post(crash))
}

// Rules -----------------------------------------------------------------------------------------

fn check_type(kind: &str) -> Result<()> {
    match kind {
        "bug" | "feature_request" => Ok(()),
        _ => Err(invalid("bad_request", "type must be bug or feature_request")),
    }
}

fn check_status(status: &str) -> Result<()> {
    match status {
        "open" | "planned" | "in_progress" | "resolved" | "rejected" => Ok(()),
        _ => Err(invalid("bad_request", "status must be open, planned, in_progress, resolved, or rejected")),
    }
}

fn check_body(body: &str) -> Result<&str> {
    let body = body.trim();
    if body.is_empty() {
        return Err(invalid("body_required", "body is required"));
    }
    if text::length(body) > BODY_MOST {
        return Err(invalid("body_too_long", format!("body must be {BODY_MOST} characters or less")));
    }
    Ok(body)
}

// Sending ---------------------------------------------------------------------------------------

async fn send(State(app): State<App>, me: Me, form: Form) -> Result<(StatusCode, Json<Value>)> {
    let files = form.files("files");
    if files.len() > PHOTOS_MOST {
        return Err(Error::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "too_many_files",
            format!("feedback can have at most {PHOTOS_MOST} media items"),
        ));
    }
    let kind = form.text("type");
    check_type(kind)?;
    let body = check_body(form.text("body"))?;
    files.iter().try_for_each(check_image)?;
    let photos = app.files.store_all(Place::Feedback, &files).await?;
    let save = async {
        let mut change = app.write.begin().await?;
        let id = sqlx::query_scalar!(
            "INSERT INTO feedbacks (user_id, type, body) VALUES ($1, $2, $3) RETURNING id",
            me.id,
            kind,
            body
        )
        .fetch_one(&mut *change)
        .await?;
        sqlx::query!(
            "INSERT INTO feedback_media (feedback_id, object_name)
            SELECT $1, name FROM unnest($2::text[]) WITH ORDINALITY AS file (name, place) ORDER BY place",
            id,
            &photos
        )
        .execute(&mut *change)
        .await?;
        change.commit().await
    };
    if let Err(error) = save.await {
        app.files.drop(&photos).await;
        return Err(error.into());
    }
    Ok((StatusCode::CREATED, Json(json!({ "message": "feedback created successfully" }))))
}

#[derive(Deserialize)]
struct Crash {
    #[serde(default)]
    message: String,
    #[serde(default)]
    stack: String,
    #[serde(default)]
    page: String,
}

impl Crash {
    /// The lengths are in bytes, because all of it goes to the log.
    fn fits(&self) -> bool {
        !self.message.is_empty() && self.message.len() <= 1200 && self.stack.len() <= 4000 && self.page.len() <= 300
    }
}

/// Writes a crash of the website to the log. `{:?}` keeps what was sent on one line.
async fn crash(State(app): State<App>, me: Me, headers: HeaderMap, Body(sent): Body<Crash>) -> Result<StatusCode> {
    if !sent.fits() {
        return Err(invalid("bad_request", "invalid request body"));
    }
    CRASHES.allow(&app.cache, me.id).await?;
    let browser = headers.get(header::USER_AGENT).and_then(|value| value.to_str().ok()).unwrap_or_default();
    tracing::warn!(
        "BROWSER CRASH page={:?} message={:?} browser={browser:?} stack={:?}",
        sent.page,
        sent.message,
        sent.stack
    );
    Ok(StatusCode::NO_CONTENT)
}

// For admins ------------------------------------------------------------------------------------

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
struct Feedback {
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
struct Asked {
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
async fn all(State(app): State<App>, Query(asked): Query<Asked>, page: Page) -> Result<Json<Paged<Feedback>>> {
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

#[derive(Deserialize)]
struct Status {
    #[serde(default)]
    status: String,
}

async fn set_status(State(app): State<App>, Path(id): Path<Uuid>, Body(sent): Body<Status>) -> Result<Json<Value>> {
    check_status(&sent.status)?;
    let changed = sqlx::query!("UPDATE feedbacks SET status = $2, updated_at = now() WHERE id = $1", id, sent.status)
        .execute(&app.write)
        .await?;
    if changed.rows_affected() == 0 {
        return Err(not_found("feedback_not_found", "feedback not found"));
    }
    Ok(Json(json!({ "message": "feedback status updated successfully" })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_sent_has_limits() {
        assert!(check_type("bug").is_ok() && check_type("praise").is_err());
        assert!(check_status("in_progress").is_ok() && check_status("done").is_err());
        assert_eq!(check_body(" hi ").unwrap(), "hi");
        assert!(check_body("  ").is_err() && check_body(&"a".repeat(5001)).is_err());
        let crash =
            |message: &str, page: &str| Crash { message: message.into(), stack: String::new(), page: page.into() };
        assert!(crash("boom", "/").fits());
        assert!(!crash("", "/").fits() && !crash("boom", &"a".repeat(301)).fits());
    }
}
