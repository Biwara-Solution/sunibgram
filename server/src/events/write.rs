//! Making, changing and deleting an event, and what an admin answers.

use axum::{Json, extract::State, http::StatusCode};
use chrono::{DateTime, NaiveDateTime, TimeZone, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Item, event_not_found, find, item};
use crate::{
    activity::{self, Kind},
    app::App,
    core::{
        error::{Error, Result, forbidden, invalid},
        files::{self, Place},
        http::{ClientIp, Form, Json as Body, Me, Path, Upload},
        text,
    },
    posts,
};

/// What the form says.
struct Fields {
    title: String,
    description: String,
    location: String,
    kind: String,
    start: Option<DateTime<Utc>>,
    end: Option<DateTime<Utc>>,
}

/// The same after checking it.
#[derive(Debug)]
struct Input {
    title: String,
    description: String,
    location: String,
    kind: String,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
}

/// A time as the clock shows it on campus, or one with its own zone. None for an empty text.
fn read_time(text: &str) -> Result<Option<DateTime<Utc>>> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    text::read_time(text)
        .or_else(|| {
            let at = ["%Y-%m-%d %H:%M:%S", "%Y-%m-%dT%H:%M"]
                .iter()
                .find_map(|layout| NaiveDateTime::parse_from_str(text, layout).ok())?;
            Some(text::WIB.from_local_datetime(&at).single()?.to_utc())
        })
        .map(Some)
        .ok_or_else(|| invalid("invalid_event_time", "invalid event time"))
}

impl Fields {
    fn read(form: &Form) -> Result<Self> {
        Ok(Self {
            title: form.text("title").trim().to_owned(),
            description: form.text("description").trim().to_owned(),
            location: form.text("location").trim().to_owned(),
            kind: match form.text("type").trim() {
                "" => "unofficial".to_owned(),
                kind => kind.to_owned(),
            },
            start: read_time(form.text("start_time"))?,
            end: read_time(form.text("end_time"))?,
        })
    }

    fn check(self, now: DateTime<Utc>) -> Result<Input> {
        if self.title.is_empty() {
            return Err(invalid("title_required", "title is required"));
        }
        if text::length(&self.title) > 255 {
            return Err(invalid("title_too_long", "title must be 255 characters or less"));
        }
        if text::length(&self.description) > 2000 {
            return Err(invalid("description_too_long", "description must be 2000 characters or less"));
        }
        if text::length(&self.location) > 255 {
            return Err(invalid("location_too_long", "location must be 255 characters or less"));
        }
        if !matches!(self.kind.as_str(), "official" | "unofficial") {
            return Err(invalid("invalid_type", "type must be official or unofficial"));
        }
        let start = self.start.ok_or_else(|| invalid("start_required", "start_time is required"))?;
        let end = self.end.ok_or_else(|| invalid("end_required", "end_time is required"))?;
        if end <= start {
            return Err(invalid("end_before_start", "end_time must be after start_time"));
        }
        if end < now {
            return Err(event_over());
        }
        let Self { title, description, location, kind, .. } = self;
        Ok(Input { title, description, location, kind, start, end })
    }
}

fn event_over() -> Error {
    invalid("event_over", "event has already ended")
}

/// A document is what its name says: its first bytes agree.
fn check_document(file: &Upload) -> Result<()> {
    files::check_size(file, 20)?;
    let start: Option<&[u8]> = match file.extension().as_str() {
        ".pdf" => Some(b"%PDF-"),
        ".docx" => Some(b"PK\x03\x04"),
        ".doc" => Some(b"\xD0\xCF\x11\xE0"),
        _ => None,
    };
    if start.is_some_and(|start| file.data.starts_with(start)) {
        Ok(())
    } else {
        Err(invalid("document_type", "document must be a .pdf, .doc or .docx file"))
    }
}

/// Every campus once. "All Regions" is a campus of its own.
async fn campuses(app: &App, form: &Form) -> Result<Vec<i64>> {
    let mut ids: Vec<i64> =
        form.texts("faculty_location_ids").iter().filter_map(|id| id.parse().ok()).filter(|id| *id > 0).collect();
    ids.sort_unstable();
    ids.dedup();
    let known = sqlx::query_scalar!(r#"SELECT count(*) AS "known!" FROM faculty_locations WHERE id = ANY($1)"#, &ids)
        .fetch_one(&app.read)
        .await?;
    if known != ids.len() as i64 {
        return Err(invalid("invalid_region", "invalid audience region"));
    }
    Ok(ids)
}

/// The new files of a form, stored.
#[derive(Default)]
struct Stored {
    banner: Option<String>,
    /// The name in storage and the name the organiser gave it.
    document: Option<(String, String)>,
}

impl Stored {
    fn files(&self) -> Vec<String> {
        self.banner.iter().chain(self.document.iter().map(|(object, _)| object)).cloned().collect()
    }
}

/// Checks both files before it stores one.
async fn store(app: &App, form: &Form) -> Result<Stored> {
    let banner = form.file("banner");
    let document = form.file("document");
    if let Some(banner) = banner {
        files::check_image(banner)?;
    }
    if let Some(document) = document {
        check_document(document)?;
    }
    let mut stored = Stored::default();
    if let Some(document) = document {
        let name = document.name.rsplit(['/', '\\']).next().unwrap_or_default().to_owned();
        stored.document = Some((app.files.store(Place::EventDocument, document).await?, name));
    }
    if let Some(banner) = banner {
        match app.files.store(Place::EventBanner, banner).await {
            Ok(name) => stored.banner = Some(name),
            Err(error) => {
                app.files.drop(&stored.files()).await;
                return Err(error);
            }
        }
    }
    Ok(stored)
}

fn document_required() -> Error {
    invalid("document_required", "document is required")
}

/// The answer to the organiser after a save.
async fn saved(app: &App, me: i64, id: Uuid) -> Result<Json<Item>> {
    let found = find(&app.write, me, true, id).await?;
    Ok(Json(item(app, found, true)))
}

pub(super) async fn create(State(app): State<App>, me: Me, form: Form) -> Result<(StatusCode, Json<Item>)> {
    let input = Fields::read(&form)?.check(Utc::now())?;
    if input.kind == "official" && form.file("document").is_none() {
        return Err(document_required());
    }
    let campuses = campuses(&app, &form).await?;
    if campuses.is_empty() {
        return Err(invalid("region_required", "at least one audience region is required"));
    }
    let stored = store(&app, &form).await?;
    let id = match insert(&app, me.id, &input, &campuses, &stored).await {
        Ok(id) => id,
        Err(error) => {
            app.files.drop(&stored.files()).await;
            return Err(error);
        }
    };
    Ok((StatusCode::CREATED, saved(&app, me.id, id).await?))
}

async fn insert(app: &App, me: i64, input: &Input, campuses: &[i64], stored: &Stored) -> Result<Uuid> {
    let (object, name) = stored.document.clone().unwrap_or_default();
    let mut change = app.write.begin().await?;
    let id = sqlx::query_scalar!(
        "INSERT INTO events (user_id, title, description, location, type, status, start_time, end_time,
            banner_object_name, document_object_name, document_name)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        RETURNING id",
        me,
        input.title,
        input.description,
        input.location,
        input.kind,
        // An official event waits for an admin. Another one is open at once.
        if input.kind == "official" { "pending" } else { "approved" },
        input.start,
        input.end,
        stored.banner.as_deref().unwrap_or_default(),
        object,
        name
    )
    .fetch_one(&mut *change)
    .await?;
    sqlx::query!(
        "INSERT INTO event_faculty_locations (event_id, faculty_location_id) SELECT $1, unnest($2::bigint[])",
        id,
        campuses
    )
    .execute(&mut *change)
    .await?;
    change.commit().await?;
    Ok(id)
}

pub(super) async fn update(State(app): State<App>, me: Me, Path(id): Path<Uuid>, form: Form) -> Result<Json<Item>> {
    let fields = Fields::read(&form)?;
    let event = sqlx::query!("SELECT user_id, status, end_time, document_object_name FROM events WHERE id = $1", id)
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(event_not_found)?;
    if event.user_id != me.id {
        return Err(forbidden("not_your_event", "forbidden"));
    }
    if event.end_time < Utc::now() || !matches!(event.status.as_str(), "pending" | "revision" | "approved") {
        return Err(invalid("event_closed", "event can no longer be edited"));
    }
    let input = fields.check(Utc::now())?;
    if input.kind == "official" && event.document_object_name.is_empty() && form.file("document").is_none() {
        return Err(document_required());
    }
    // None keeps the campuses as they are.
    let campuses = campuses(&app, &form).await?;
    let stored = store(&app, &form).await?;
    let clear_banner = form.text("clear_banner") == "true";
    if let Err(error) = change(&app, id, &event.status, &input, &campuses, &stored, clear_banner).await {
        app.files.drop(&stored.files()).await;
        return Err(error);
    }
    // The posts of the event show its name.
    posts::forget(&app, &posts::newest_of_event(&app, id).await?).await;
    saved(&app, me.id, id).await
}

async fn change(
    app: &App,
    id: Uuid,
    status: &str,
    input: &Input,
    campuses: &[i64],
    stored: &Stored,
    clear_banner: bool,
) -> Result<()> {
    let banner = stored.banner.clone().or_else(|| clear_banner.then(String::new));
    let (object, name) = stored.document.clone().unzip();
    let mut change = app.write.begin().await?;
    // What an admin approved or asked to change is checked again. Only an approved unofficial event that
    // stays unofficial stays open.
    let changed = sqlx::query!(
        "UPDATE events SET title = $3, description = $4, location = $5, type = $6, start_time = $7, end_time = $8,
            status = CASE WHEN status = 'approved' AND type = 'unofficial' AND $12
                THEN status ELSE 'pending' END,
            banner_object_name = COALESCE($9, banner_object_name),
            document_object_name = COALESCE($10, document_object_name),
            document_name = COALESCE($11, document_name),
            updated_at = now()
        WHERE id = $1 AND status = $2",
        id,
        status,
        input.title,
        input.description,
        input.location,
        input.kind,
        input.start,
        input.end,
        banner,
        object,
        name,
        input.kind == "unofficial"
    )
    .execute(&mut *change)
    .await?;
    if changed.rows_affected() == 0 {
        return Err(invalid("event_changed", "the event changed while you were editing, open it again"));
    }
    if !campuses.is_empty() {
        sqlx::query!("DELETE FROM event_faculty_locations WHERE event_id = $1", id).execute(&mut *change).await?;
        sqlx::query!(
            "INSERT INTO event_faculty_locations (event_id, faculty_location_id) SELECT $1, unnest($2::bigint[])",
            id,
            campuses
        )
        .execute(&mut *change)
        .await?;
    }
    change.commit().await?;
    Ok(())
}

/// The organiser's own open event with people who go is cancelled and stays for them. Every other one is
/// gone.
pub(super) async fn remove(State(app): State<App>, me: Me, ip: ClientIp, Path(id): Path<Uuid>) -> Result<Json<Value>> {
    // Before the delete, because afterwards they cannot be found.
    let shown = posts::newest_of_event(&app, id).await?;
    let mut change = app.write.begin().await?;
    let event = sqlx::query!(
        "SELECT user_id, title, status, end_time, participant_count FROM events WHERE id = $1 FOR UPDATE",
        id
    )
    .fetch_optional(&mut *change)
    .await?
    .ok_or_else(event_not_found)?;
    if event.user_id != me.id && !me.is_admin() {
        return Err(forbidden("not_your_event", "forbidden"));
    }
    let cancel = event.user_id == me.id
        && event.status == "approved"
        && event.end_time >= Utc::now()
        && event.participant_count > 0;
    if cancel {
        sqlx::query!("UPDATE events SET status = 'cancelled', updated_at = now() WHERE id = $1", id)
            .execute(&mut *change)
            .await?;
    } else {
        sqlx::query!("DELETE FROM events WHERE id = $1", id).execute(&mut *change).await?;
    }
    sqlx::query!("INSERT INTO deletions (kind, name, actor_user_id) VALUES ('event', $1, $2)", event.title, me.id)
        .execute(&mut *change)
        .await?;
    change.commit().await?;
    if cancel {
        activity::tell_about_event(&app, Kind::EventCancelled, id);
    } else {
        posts::forget(&app, &shown).await;
    }
    tracing::info!("AUDIT event_delete user_id={} event_id={id} ip={}", me.id, ip.0);
    Ok(Json(json!({ "message": "event deleted successfully" })))
}

// What an admin answers -------------------------------------------------------------------------

#[derive(Deserialize)]
pub(super) struct Approval {
    #[serde(default)]
    version: i64,
}

#[derive(Deserialize)]
pub(super) struct Refusal {
    #[serde(default)]
    reason: String,
}

#[derive(Deserialize)]
pub(super) struct Revision {
    #[serde(default)]
    note: String,
}

/// An admin approves only the text that they read.
pub(super) async fn approve(
    State(app): State<App>,
    me: Me,
    Path(id): Path<Uuid>,
    Body(asked): Body<Approval>,
) -> Result<Json<Value>> {
    // A number that is no time matches no event.
    let version = DateTime::from_timestamp_micros(asked.version).unwrap_or_default();
    review(&app, me.id, id, Kind::EventApproved, "approved", "", &["pending"], Some(version)).await
}

pub(super) async fn decline(
    State(app): State<App>,
    me: Me,
    Path(id): Path<Uuid>,
    Body(asked): Body<Refusal>,
) -> Result<Json<Value>> {
    let reason = asked.reason.trim();
    if reason.is_empty() {
        return Err(invalid("reason_required", "reason is required"));
    }
    review(&app, me.id, id, Kind::EventDeclined, "declined", reason, &["pending"], None).await
}

pub(super) async fn ask_revision(
    State(app): State<App>,
    me: Me,
    Path(id): Path<Uuid>,
    Body(asked): Body<Revision>,
) -> Result<Json<Value>> {
    let note = asked.note.trim();
    if note.is_empty() {
        return Err(invalid("note_required", "note is required"));
    }
    review(&app, me.id, id, Kind::EventRevision, "revision", note, &["pending", "approved"], None).await
}

#[allow(clippy::too_many_arguments)]
async fn review(
    app: &App,
    admin: i64,
    id: Uuid,
    notice: Kind,
    status: &str,
    note: &str,
    from: &[&str],
    version: Option<DateTime<Utc>>,
) -> Result<Json<Value>> {
    if text::length(note) > 1000 {
        return Err(invalid("note_too_long", "note must be 1000 characters or less"));
    }
    let from: Vec<String> = from.iter().map(|status| (*status).to_owned()).collect();
    // One statement, so the organiser cannot change the text between the check and the answer.
    let answered = sqlx::query!(
        "WITH changed AS (
            UPDATE events SET status = $2, updated_at = now()
            WHERE id = $1 AND status = ANY($3) AND ($4::timestamptz IS NULL OR updated_at = $4)
            RETURNING id
        )
        INSERT INTO event_reviews (event_id, admin_id, action, note) SELECT id, $5, $2, $6 FROM changed",
        id,
        status,
        &from,
        version,
        admin,
        note
    )
    .execute(&app.write)
    .await?;
    if answered.rows_affected() == 0 {
        let now = sqlx::query_scalar!("SELECT updated_at FROM events WHERE id = $1", id)
            .fetch_optional(&app.write)
            .await?
            .ok_or_else(event_not_found)?;
        return Err(if version.is_some_and(|version| version != now) {
            invalid("event_changed", "the organiser changed this event, open it again")
        } else {
            invalid("event_answered", "event is not waiting for this answer any more")
        });
    }
    activity::tell_about_event(app, notice, id);
    Ok(Json(json!({ "message": "event reviewed successfully" })))
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;

    #[test]
    fn event_times_are_those_of_campus() {
        let at = Utc.with_ymd_and_hms(2027, 1, 8, 11, 30, 0).unwrap();
        for sent in ["2027-01-08 18:30:00", "2027-01-08 18:30", "2027-01-08T18:30", "2027-01-08T11:30:00Z"] {
            assert_eq!(read_time(sent).unwrap(), Some(at), "{sent}");
        }
        assert_eq!(read_time(" ").unwrap(), None);
        assert_eq!(read_time("tomorrow").unwrap_err().message, "invalid event time");
    }

    #[test]
    fn an_event_is_checked_before_it_is_saved() {
        let now = Utc::now();
        let fields = || Fields {
            title: "Movie night".into(),
            description: String::new(),
            location: String::new(),
            kind: "unofficial".into(),
            start: Some(now - TimeDelta::hours(1)),
            end: Some(now + TimeDelta::hours(1)),
        };
        assert!(fields().check(now).is_ok(), "an event that runs now");
        let code = |fields: Fields| fields.check(now).unwrap_err().code;
        assert_eq!(code(Fields { title: String::new(), ..fields() }), "title_required");
        assert_eq!(code(Fields { description: "a".repeat(2001), ..fields() }), "description_too_long");
        assert_eq!(code(Fields { kind: "party".into(), ..fields() }), "invalid_type");
        assert_eq!(code(Fields { start: None, ..fields() }), "start_required");
        assert_eq!(code(Fields { end: Some(now - TimeDelta::hours(2)), ..fields() }), "end_before_start");
        let past = Fields { start: Some(now - TimeDelta::hours(3)), end: Some(now - TimeDelta::hours(2)), ..fields() };
        assert_eq!(code(past), "event_over");
    }

    #[test]
    fn a_document_is_what_its_name_says() {
        let file = |name: &str, data: &'static [u8]| Upload { name: name.into(), data: data.into() };
        assert!(check_document(&file("plan.PDF", b"%PDF-1.7")).is_ok());
        assert!(check_document(&file("plan.pdf", b"<html>")).is_err());
        assert!(check_document(&file("plan.exe", b"%PDF-1.7")).is_err());
    }
}
