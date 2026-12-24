//! Reports about posts and people. A report keeps what it was about, so it still makes sense when the
//! post is gone.

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    middleware::from_fn_with_state,
    routing::{delete, get, post, put},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    activity,
    admin::Paged,
    app::App,
    core::{
        db::like,
        error::{Error, Result, internal, invalid, not_found, refused_by},
        http::{Json as Body, Me, Page, Path, Query, admins_only},
        text,
    },
    people::user_not_found,
    posts::{self, list, post_not_found, view, write},
};

const EXPLANATION_MOST: usize = 2000;
const PENDING: &str = "pending";

pub fn routes(app: &App) -> Router<App> {
    let admin = Router::new()
        .route("/reports", get(all))
        .route("/reports/{id}", get(one))
        .route("/reports/{id}/status", put(set_status))
        .route("/reports/{id}/post", delete(remove_post))
        .route_layer(from_fn_with_state(app.clone(), admins_only));
    admin.route("/reports", post(report))
}

// Rules -----------------------------------------------------------------------------------------

enum About {
    Person(i64),
    Post(i64),
}

#[derive(Deserialize)]
struct NewReport {
    reported_user_id: Option<i64>,
    reported_post_id: Option<i64>,
    #[serde(default)]
    violation_id: String,
    #[serde(default)]
    explanation: String,
}

impl NewReport {
    fn checked(&self, me: i64) -> Result<(About, Uuid, &str)> {
        let violation = self.violation_id.parse().map_err(|_| invalid("bad_request", "invalid violation id"))?;
        let explanation = self.explanation.trim();
        if text::length(explanation) > EXPLANATION_MOST {
            return Err(invalid("explanation_too_long", "explanation must be 2000 characters or less"));
        }
        let about = match (self.reported_user_id, self.reported_post_id) {
            (Some(user), None) if user == me => {
                return Err(invalid("report_self", "you cannot report yourself"));
            }
            (Some(user), None) => About::Person(user),
            (None, Some(post)) => About::Post(post),
            _ => return Err(invalid("bad_request", "exactly one reported_user_id or reported_post_id is required")),
        };
        Ok((about, violation, explanation))
    }
}

fn check_status(status: &str) -> Result<()> {
    match status {
        PENDING | "resolved" | "rejected" => Ok(()),
        _ => Err(invalid("bad_request", "invalid report status")),
    }
}

fn answered() -> Error {
    invalid("report_answered", "report was already answered")
}

fn report_not_found() -> Error {
    not_found("report_not_found", "report not found")
}

fn refused(error: sqlx::Error) -> Error {
    match refused_by(&error) {
        Some("reports_violation_id_fkey") => not_found("violation_not_found", "violation not found"),
        Some("uq_reports_open_post" | "uq_reports_open_person") => {
            invalid("report_open", "this person already has an open report about the same thing")
        }
        _ => internal(error),
    }
}

// Sending ---------------------------------------------------------------------------------------

/// A second report about the same thing is accepted and not saved while the first one is open.
async fn report(State(app): State<App>, me: Me, Body(sent): Body<NewReport>) -> Result<(StatusCode, Json<Value>)> {
    let (about, violation, explanation) = sent.checked(me.id)?;
    match about {
        About::Post(post) => {
            let there = sqlx::query_scalar!(
                r#"SELECT EXISTS (SELECT 1 FROM threads t JOIN users u ON u.user_id = t.user_id
                    WHERE t.thread_id = $1 AND u.delete_after IS NULL) AS "there!""#,
                post
            )
            .fetch_one(&app.write)
            .await?;
            if !there {
                return Err(not_found("post_not_found", "reported post not found"));
            }
            sqlx::query!(
                "INSERT INTO reports (reporter_id, about, reported_user_id, reported_post_id, post_text,
                    violation_id, explanation)
                SELECT $1, CASE WHEN parent_id IS NULL THEN 'post' ELSE 'reply' END, user_id, thread_id, content, $2, $3
                FROM threads WHERE thread_id = $4
                ON CONFLICT DO NOTHING",
                me.id,
                violation,
                explanation,
                post
            )
            .execute(&app.write)
            .await
            .map_err(refused)?;
        }
        About::Person(user) => {
            let there = sqlx::query_scalar!(
                r#"SELECT EXISTS (SELECT 1 FROM users WHERE user_id = $1 AND delete_after IS NULL) AS "there!""#,
                user
            )
            .fetch_one(&app.write)
            .await?;
            if !there {
                return Err(user_not_found());
            }
            sqlx::query!(
                "INSERT INTO reports (reporter_id, about, reported_user_id, violation_id, explanation)
                VALUES ($1, 'person', $2, $3, $4)
                ON CONFLICT DO NOTHING",
                me.id,
                user,
                violation,
                explanation
            )
            .execute(&app.write)
            .await
            .map_err(refused)?;
        }
    }
    Ok((StatusCode::CREATED, Json(json!({ "message": "report submitted successfully" }))))
}

// Reading ---------------------------------------------------------------------------------------

#[derive(sqlx::FromRow)]
struct Found {
    id: Uuid,
    about: String,
    status: String,
    violation: String,
    reporter_id: Option<i64>,
    reporter_name: String,
    reported_user_id: Option<i64>,
    person_name: Option<String>,
    person_avatar: Option<String>,
    reported_post_id: Option<i64>,
    post_text: String,
    has_media: bool,
    explanation: String,
    created_at: DateTime<Utc>,
    closed_by_name: Option<String>,
    closed_at: Option<DateTime<Utc>>,
}

macro_rules! columns {
    () => {
        "SELECT reports.id, reports.about, reports.status, violations.name AS violation, reports.reporter_id,
            COALESCE(reporter.user_name, '') AS reporter_name, reports.reported_user_id,
            person.user_name AS person_name,
            (SELECT p.avatar_object_name FROM user_profiles p WHERE p.user_id = reports.reported_user_id)
                AS person_avatar,
            reports.reported_post_id, reports.post_text,
            EXISTS (SELECT 1 FROM thread_media m WHERE m.thread_id = reports.reported_post_id) AS has_media,
            reports.explanation, reports.created_at, closer.user_name AS closed_by_name, reports.closed_at "
    };
}

macro_rules! tables {
    () => {
        "FROM reports
        JOIN violations ON violations.id = reports.violation_id
        LEFT JOIN users reporter ON reporter.user_id = reports.reporter_id
        LEFT JOIN users person ON person.user_id = reports.reported_user_id
        LEFT JOIN users closer ON closer.user_id = reports.closed_by "
    };
}

/// $1 is the status, $2 the words and $3 the pattern of the words. Empty means all.
macro_rules! asked {
    () => {
        "WHERE ($1 = '' OR reports.status = $1)
            AND ($2 = '' OR reports.post_text ILIKE $3 OR person.user_name ILIKE $3
                OR reporter.user_name ILIKE $3 OR violations.name ILIKE $3)"
    };
}

#[derive(Serialize)]
struct Person {
    user_id: i64,
    username: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    avatar_url: String,
}

#[derive(Serialize)]
struct Report {
    id: Uuid,
    about: String,
    status: String,
    #[serde(rename = "type")]
    violation: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    person: Option<Person>,
    #[serde(skip_serializing_if = "Option::is_none")]
    post_id: Option<i64>,
    text: String,
    has_media: bool,
    reporter: Person,
    explanation: String,
    created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    closed_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    closed_at: Option<String>,
}

impl Found {
    fn view(self, app: &App) -> Report {
        let avatar_url = app.files.url(self.person_avatar.as_deref().unwrap_or_default());
        Report {
            id: self.id,
            about: self.about,
            status: self.status,
            violation: self.violation,
            person: self.reported_user_id.map(|user_id| Person {
                user_id,
                username: self.person_name.unwrap_or_default(),
                avatar_url,
            }),
            post_id: self.reported_post_id,
            text: self.post_text,
            has_media: self.has_media,
            // 0 is an account that is deleted.
            reporter: Person {
                user_id: self.reporter_id.unwrap_or(0),
                username: self.reporter_name,
                avatar_url: String::new(),
            },
            explanation: self.explanation,
            created_at: text::time(self.created_at),
            closed_by: self.closed_by_name,
            closed_at: self.closed_at.map(text::time),
        }
    }
}

#[derive(Deserialize)]
struct Asked {
    #[serde(default)]
    q: String,
    #[serde(default)]
    status: String,
}

/// What waits for an answer comes first, from the oldest.
async fn all(State(app): State<App>, Query(asked): Query<Asked>, page: Page) -> Result<Json<Paged<Report>>> {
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

async fn find(app: &App, id: Uuid) -> Result<Found> {
    sqlx::query_as::<_, Found>(concat!(columns!(), tables!(), "WHERE reports.id = $1"))
        .bind(id)
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(report_not_found)
}

#[derive(Serialize)]
struct Details {
    #[serde(flatten)]
    report: Report,
    #[serde(skip_serializing_if = "Option::is_none")]
    post: Option<view::Item>,
    /// More reports about the same person, open or closed.
    other_reports: i64,
    /// More open reports about the same post.
    same_post: i64,
}

async fn one(State(app): State<App>, Path(id): Path<Uuid>) -> Result<Json<Details>> {
    let found = find(&app, id).await?;
    let others = sqlx::query!(
        r#"SELECT count(*) AS "person!",
            count(*) FILTER (WHERE status = 'pending' AND reported_post_id = $1) AS "same_post!"
        FROM reports WHERE reported_user_id = $2 AND id <> $3"#,
        found.reported_post_id,
        found.reported_user_id,
        id
    )
    .fetch_one(&app.read)
    .await?;
    // An admin sees the reported post also when it is private, so nobody is asked about here.
    let mut post = None;
    if let Some(reported) = found.reported_post_id
        && let Some(loaded) = posts::load(&app, &[reported]).await?.remove(&reported)
    {
        let row = list::Found {
            thread_id: reported,
            parent_id: loaded.parent_id,
            original_thread_id: loaded.original_id,
            at: None,
        };
        let rows = list::rows_of(&app, vec![row]).await?;
        post = view::items(&app, 0, rows).await?.pop();
    }
    Ok(Json(Details { report: found.view(&app), post, other_reports: others.person, same_post: others.same_post }))
}

// Answering -------------------------------------------------------------------------------------

/// Closes these reports, or opens closed ones again. Returns the ids that changed.
async fn mark(app: &App, ids: &[Uuid], admin: i64, status: &str) -> Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        "UPDATE reports SET status = $2::text,
            closed_by = CASE WHEN $2::text <> 'pending' THEN $3::bigint END,
            closed_at = CASE WHEN $2::text <> 'pending' THEN now() END, updated_at = now()
        WHERE id = ANY($1) AND (status = 'pending') <> ($2::text = 'pending')
        RETURNING id",
        ids,
        status,
        admin
    )
    .fetch_all(&app.write)
    .await
    .map_err(refused)
}

#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    status: String,
}

fn done() -> Json<Value> {
    Json(json!({ "message": "report answered successfully" }))
}

async fn set_status(
    State(app): State<App>,
    me: Me,
    Path(id): Path<Uuid>,
    Body(sent): Body<Answer>,
) -> Result<Json<Value>> {
    check_status(&sent.status)?;
    if mark(&app, &[id], me.id, &sent.status).await?.is_empty() {
        find(&app, id).await?;
        return Err(answered());
    }
    Ok(done())
}

/// Deletes the post, closes every open report about it and tells the author why.
async fn remove_post(State(app): State<App>, me: Me, Path(id): Path<Uuid>) -> Result<Json<Value>> {
    let found = find(&app, id).await?;
    if found.status != PENDING {
        return Err(answered());
    }
    let post = found.reported_post_id.ok_or_else(post_not_found)?;
    // Read before the delete, because afterwards the reports no longer name the post.
    let about: Vec<Uuid> =
        sqlx::query_scalar!("SELECT id FROM reports WHERE reported_post_id = $1 AND status = 'pending'", post)
            .fetch_all(&app.write)
            .await?;
    write::remove(&app, post).await?;
    if !mark(&app, &about, me.id, "resolved").await?.contains(&id) {
        return Err(answered());
    }
    activity::tell_post_removed(&app, id);
    Ok(done())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_is_about_one_thing() {
        let report = |user, post, explanation: &str| NewReport {
            reported_user_id: user,
            reported_post_id: post,
            violation_id: Uuid::nil().to_string(),
            explanation: explanation.into(),
        };
        assert!(report(Some(2), None, " rude ").checked(1).is_ok_and(|(_, _, text)| text == "rude"));
        assert!(report(None, Some(5), "").checked(1).is_ok());
        for (name, wrong) in [
            ("nothing", report(None, None, "")),
            ("both", report(Some(2), Some(5), "")),
            ("yourself", report(Some(1), None, "")),
            ("too long", report(Some(2), None, &"a".repeat(2001))),
        ] {
            assert!(wrong.checked(1).is_err(), "{name}");
        }
        assert!(check_status("resolved").is_ok() && check_status("done").is_err());
    }
}
