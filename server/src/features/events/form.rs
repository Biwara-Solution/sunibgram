use super::event::{Item, find, item};
use crate::{
    app::App,
    platform::{
        error::{Error, Result, invalid},
        files::{self, Place},
        http::{Form, Upload},
        text,
    },
};
use axum::Json;
use chrono::{DateTime, NaiveDateTime, TimeZone, Utc};
use uuid::Uuid;

/// What the form says.
pub(super) struct Fields {
    pub(super) title: String,
    pub(super) description: String,
    pub(super) location: String,
    pub(super) kind: String,
    pub(super) start: Option<DateTime<Utc>>,
    pub(super) end: Option<DateTime<Utc>>,
}

/// The same after checking it.
#[derive(Debug)]
pub(super) struct Input {
    pub(super) title: String,
    pub(super) description: String,
    pub(super) location: String,
    pub(super) kind: String,
    pub(super) start: DateTime<Utc>,
    pub(super) end: DateTime<Utc>,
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
    pub(super) fn read(form: &Form) -> Result<Self> {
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

    pub(super) fn check(self, now: DateTime<Utc>) -> Result<Input> {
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
pub(super) async fn campuses(app: &App, form: &Form) -> Result<Vec<i64>> {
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
pub(super) struct Stored {
    pub(super) banner: Option<String>,
    /// The name in storage and the name the organiser gave it.
    pub(super) document: Option<(String, String)>,
}

impl Stored {
    pub(super) fn files(&self) -> Vec<String> {
        self.banner.iter().chain(self.document.iter().map(|(object, _)| object)).cloned().collect()
    }
}

/// Checks both files before it stores one.
pub(super) async fn store(app: &App, form: &Form) -> Result<Stored> {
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

pub(super) fn document_required() -> Error {
    invalid("document_required", "document is required")
}

/// The answer to the organiser after a save.
pub(super) async fn saved(app: &App, me: i64, id: Uuid) -> Result<Json<Item>> {
    let found = find(&app.write, me, true, id).await?;
    Ok(Json(item(app, found, true)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeDelta;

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
