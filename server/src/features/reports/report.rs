use crate::{
    app::App,
    platform::{
        error::{Error, Result, invalid, not_found, refused_by},
        text,
    },
};
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

pub(super) const EXPLANATION_MOST: usize = 2000;

pub(super) const PENDING: &str = "pending";

pub(super) fn check_status(status: &str) -> Result<()> {
    match status {
        PENDING | "resolved" | "rejected" => Ok(()),
        _ => Err(invalid("bad_request", "invalid report status")),
    }
}

pub(super) fn answered() -> Error {
    invalid("report_answered", "report was already answered")
}

fn report_not_found() -> Error {
    not_found("report_not_found", "report not found")
}

pub(super) fn refused(error: sqlx::Error) -> Error {
    match refused_by(&error) {
        Some("reports_violation_id_fkey") => not_found("violation_not_found", "violation not found"),
        Some("uq_reports_open_post" | "uq_reports_open_person") => {
            invalid("report_open", "this person already has an open report about the same thing")
        }
        _ => error.into(),
    }
}

#[derive(sqlx::FromRow)]
pub(super) struct Found {
    pub(super) id: Uuid,
    pub(super) about: String,
    pub(super) status: String,
    pub(super) violation: String,
    pub(super) reporter_id: Option<i64>,
    pub(super) reporter_name: String,
    pub(super) reported_user_id: Option<i64>,
    pub(super) person_name: Option<String>,
    pub(super) person_avatar: Option<String>,
    pub(super) reported_post_id: Option<i64>,
    pub(super) post_text: String,
    pub(super) has_media: bool,
    pub(super) explanation: String,
    pub(super) created_at: DateTime<Utc>,
    pub(super) closed_by_name: Option<String>,
    pub(super) closed_at: Option<DateTime<Utc>>,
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
pub(super) use columns;

macro_rules! tables {
    () => {
        "FROM reports
        JOIN violations ON violations.id = reports.violation_id
        LEFT JOIN users reporter ON reporter.user_id = reports.reporter_id
        LEFT JOIN users person ON person.user_id = reports.reported_user_id
        LEFT JOIN users closer ON closer.user_id = reports.closed_by "
    };
}
pub(super) use tables;

#[derive(Serialize)]
pub(super) struct Person {
    pub(super) user_id: i64,
    pub(super) username: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(super) avatar_url: String,
}

#[derive(Serialize)]
pub(super) struct Report {
    pub(super) id: Uuid,
    pub(super) about: String,
    pub(super) status: String,
    #[serde(rename = "type")]
    pub(super) violation: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) person: Option<Person>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) post_id: Option<i64>,
    pub(super) text: String,
    pub(super) has_media: bool,
    pub(super) reporter: Person,
    pub(super) explanation: String,
    pub(super) created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) closed_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) closed_at: Option<String>,
}

impl Found {
    pub(super) fn view(self, app: &App) -> Report {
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

pub(super) async fn find(app: &App, id: Uuid) -> Result<Found> {
    sqlx::query_as::<_, Found>(concat!(columns!(), tables!(), "WHERE reports.id = $1"))
        .bind(id)
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(report_not_found)
}
