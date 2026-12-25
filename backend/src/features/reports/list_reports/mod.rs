use super::report::{Found, Report, check_status, columns, tables};
use crate::{
    app::App,
    features::admin::paged::Paged,
    platform::{
        db::like,
        error::Result,
        http::{Page, Query},
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;

/// $1 is the status, $2 the words and $3 the pattern of the words. Empty means all.
macro_rules! asked {
    () => {
        "WHERE ($1 = '' OR reports.status = $1)
            AND ($2 = '' OR reports.post_text ILIKE $3 OR person.user_name ILIKE $3
                OR reporter.user_name ILIKE $3 OR violations.name ILIKE $3)"
    };
}

#[derive(Deserialize)]
pub(super) struct Asked {
    #[serde(default)]
    q: String,
    #[serde(default)]
    status: String,
}

/// What waits for an answer comes first, from the oldest.
pub(super) async fn all(State(app): State<App>, Query(asked): Query<Asked>, page: Page) -> Result<Json<Paged<Report>>> {
    if !asked.status.is_empty() {
        check_status(&asked.status)?;
    }
    let words = asked.q.trim();
    let pattern = like(words);
    let total = sqlx::query_scalar::<_, i64>(concat!("SELECT count(*) ", tables!(), asked!()))
        .bind(&asked.status)
        .bind(words)
        .bind(&pattern)
        .persistent(false)
        .fetch_one(&app.read);
    let rows = sqlx::query_as::<_, Found>(concat!(
        columns!(),
        tables!(),
        asked!(),
        " ORDER BY reports.status <> 'pending', CASE WHEN reports.status = 'pending' THEN reports.created_at END,
            reports.created_at DESC, reports.id
        LIMIT $4 OFFSET $5"
    ))
    .bind(&asked.status)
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
