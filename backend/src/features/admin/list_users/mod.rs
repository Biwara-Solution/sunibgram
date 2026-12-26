use super::paged::Paged;
use crate::{
    app::App,
    features::people::show_profile::Faculty,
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

#[derive(sqlx::FromRow)]
pub(super) struct Row {
    pub(super) user_id: i64,
    pub(super) name: String,
    pub(super) user_name: String,
    pub(super) email: String,
    pub(super) role_name: String,
    pub(super) avatar: String,
    pub(super) faculty_id: Option<i64>,
    pub(super) faculty_name: Option<String>,
    pub(super) created_at: DateTime<Utc>,
    pub(super) closed_at: Option<DateTime<Utc>>,
    pub(super) closed_reason: Option<String>,
}

#[derive(Serialize)]
pub(super) struct Account {
    pub(super) user_id: i64,
    pub(super) name: String,
    pub(super) username: String,
    pub(super) email: String,
    pub(super) role_name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(super) avatar_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) faculty: Option<Faculty>,
    pub(super) created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) closed_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) closed_reason: Option<String>,
}

impl Row {
    pub(super) fn view(self, app: &App) -> Account {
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
pub(super) struct Asked {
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

pub(super) async fn list(
    State(app): State<App>,
    Query(asked): Query<Asked>,
    page: Page,
) -> Result<Json<Paged<Account>>> {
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
