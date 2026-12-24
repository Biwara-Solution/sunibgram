//! The people page of the admin. Accounts that are leaving by their own wish are not there.

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::Paged;
use crate::{
    app::App,
    auth::leaving,
    core::{
        db::like,
        error::Result,
        http::{Json as Body, Me, Page, Path, Query},
        text,
    },
    people::{profile::Faculty, user_not_found},
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/admin/users", get(list))
        .route("/admin/users/{id}", get(one))
        .route("/admin/users/{id}/close", post(close))
        .route("/admin/users/{id}/reopen", post(reopen))
}

#[derive(sqlx::FromRow)]
struct Row {
    user_id: i64,
    name: String,
    user_name: String,
    email: String,
    role_name: String,
    avatar: String,
    faculty_id: Option<i64>,
    faculty_name: Option<String>,
    created_at: DateTime<Utc>,
    closed_at: Option<DateTime<Utc>>,
    closed_reason: Option<String>,
}

#[derive(Serialize)]
struct Account {
    user_id: i64,
    name: String,
    username: String,
    email: String,
    role_name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    avatar_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    faculty: Option<Faculty>,
    created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    closed_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    closed_reason: Option<String>,
}

impl Row {
    fn view(self, app: &App) -> Account {
        Account {
            user_id: self.user_id,
            name: self.name,
            username: self.user_name,
            email: self.email,
            role_name: self.role_name,
            avatar_url: app.files.url(&self.avatar),
            faculty: self
                .faculty_id
                .zip(self.faculty_name)
                .map(|(faculty_id, faculty_name)| Faculty { faculty_id, faculty_name }),
            created_at: text::time(self.created_at),
            closed_at: self.closed_at,
            closed_reason: self.closed_reason,
        }
    }
}

#[derive(Deserialize)]
struct Asked {
    #[serde(default)]
    q: String,
    #[serde(default)]
    role: String,
}

/// $1 is the role, $2 the words and $3 the pattern of the words. Empty means everyone.
macro_rules! found {
    () => {
        "FROM users u
        JOIN roles r ON r.role_id = u.role_id
        LEFT JOIN user_profiles p ON p.user_id = u.user_id
        LEFT JOIN faculties f ON f.faculty_id = u.faculty_id
        WHERE (u.delete_after IS NULL OR u.closed_at IS NOT NULL)
            AND ($1 = '' OR u.role_id = (SELECT role_id FROM roles WHERE name = $1))
            AND ($2 = '' OR u.user_name ILIKE $3 OR u.name ILIKE $3 OR u.email ILIKE $3)"
    };
}

async fn list(State(app): State<App>, Query(asked): Query<Asked>, page: Page) -> Result<Json<Paged<Account>>> {
    let words = asked.q.trim();
    let pattern = like(words);
    let total = sqlx::query_scalar::<_, i64>(concat!("SELECT count(*) ", found!()))
        .bind(&asked.role)
        .bind(words)
        .bind(&pattern)
        .persistent(false)
        .fetch_one(&app.read);
    let rows = sqlx::query_as::<_, Row>(concat!(
        "SELECT u.user_id, u.name, u.user_name, u.email, r.name AS role_name,
            COALESCE(p.avatar_object_name, '') AS avatar, u.faculty_id, f.faculty_name, u.created_at,
            u.closed_at, u.closed_reason ",
        found!(),
        " ORDER BY u.created_at DESC, u.user_id DESC LIMIT $4 OFFSET $5"
    ))
    .bind(&asked.role)
    .bind(words)
    .bind(&pattern)
    .bind(page.limit)
    .bind(page.offset())
    .persistent(false)
    .fetch_all(&app.read);
    let (total, rows) = tokio::try_join!(total, rows)?;
    let data = rows.into_iter().map(|row| row.view(&app)).collect();
    Ok(Json(Paged::new(data, total, &page)))
}

#[derive(Serialize)]
struct Details {
    #[serde(flatten)]
    account: Account,
    follower_count: i32,
    post_count: i64,
    report_count: i64,
}

async fn one(State(app): State<App>, Path(user): Path<i64>) -> Result<Json<Details>> {
    let found = sqlx::query!(
        r#"SELECT u.user_id, u.name, u.user_name, u.email, r.name AS role_name,
            COALESCE(p.avatar_object_name, '') AS "avatar!", u.faculty_id, f.faculty_name AS "faculty_name?",
            u.created_at, u.closed_at, u.closed_reason, u.follower_count,
            (SELECT count(*) FROM threads t WHERE t.user_id = u.user_id AND t.type <> 'REPOST') AS "posts!",
            (SELECT count(*) FROM reports s WHERE s.reported_user_id = u.user_id) AS "reports!"
        FROM users u
        JOIN roles r ON r.role_id = u.role_id
        LEFT JOIN user_profiles p ON p.user_id = u.user_id
        LEFT JOIN faculties f ON f.faculty_id = u.faculty_id
        WHERE u.user_id = $1 AND (u.delete_after IS NULL OR u.closed_at IS NOT NULL)"#,
        user
    )
    .fetch_optional(&app.read)
    .await?
    .ok_or_else(user_not_found)?;
    let row = Row {
        user_id: found.user_id,
        name: found.name,
        user_name: found.user_name,
        email: found.email,
        role_name: found.role_name,
        avatar: found.avatar,
        faculty_id: found.faculty_id,
        faculty_name: found.faculty_name,
        created_at: found.created_at,
        closed_at: found.closed_at,
        closed_reason: found.closed_reason,
    };
    Ok(Json(Details {
        account: row.view(&app),
        follower_count: found.follower_count,
        post_count: found.posts,
        report_count: found.reports,
    }))
}

#[derive(Deserialize)]
struct Reason {
    #[serde(default)]
    reason: String,
}

async fn close(State(app): State<App>, me: Me, Path(user): Path<i64>, Body(sent): Body<Reason>) -> Result<StatusCode> {
    leaving::close(&app, me.id, user, &sent.reason).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn reopen(State(app): State<App>, Path(user): Path<i64>) -> Result<StatusCode> {
    leaving::reopen(&app, user).await?;
    Ok(StatusCode::NO_CONTENT)
}
