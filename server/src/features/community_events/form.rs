use crate::platform::{
    error::{Result, invalid},
    http::Form,
    text,
};
use chrono::{DateTime, NaiveDateTime, TimeZone, Utc};
use sqlx::PgConnection;

const TITLE_MOST: usize = 255;

const DESCRIPTION_MOST: usize = 2000;

const LOCATION_MOST: usize = 255;

const INVITEES_MOST: usize = 200;

pub struct Fields {
    pub(super) title: String,
    pub(super) description: String,
    pub(super) location: String,
    pub(super) start: DateTime<Utc>,
    pub(super) end: DateTime<Utc>,
    /// None when the form does not mention the invited people at all.
    pub(super) invited: Option<Vec<i64>>,
}

/// The value of a date field, or a time with seconds or its own zone.
fn read_time(value: &str) -> Option<DateTime<Utc>> {
    let value = value.trim();
    text::read_time(value).or_else(|| {
        let at = ["%Y-%m-%d %H:%M:%S", "%Y-%m-%dT%H:%M"]
            .iter()
            .find_map(|format| NaiveDateTime::parse_from_str(value, format).ok())?;
        Some(text::WIB.from_local_datetime(&at).single()?.to_utc())
    })
}

pub(super) fn read_fields(form: &Form) -> Result<Fields> {
    let time =
        |name: &str| read_time(form.text(name)).ok_or_else(|| invalid("bad_request", format!("{name} is invalid")));
    let (start, end) = (time("start_time")?, time("end_time")?);
    let title = form.text("title").trim();
    if title.is_empty() {
        return Err(invalid("title_required", "title is required"));
    }
    if text::length(title) > TITLE_MOST {
        return Err(invalid("title_too_long", "title must be 255 characters or less"));
    }
    if end <= start {
        return Err(invalid("end_before_start", "end_time must be after start_time"));
    }
    let description = form.text("description").trim();
    if text::length(description) > DESCRIPTION_MOST {
        return Err(invalid("description_too_long", "description must be 2000 characters or less"));
    }
    let location = form.text("location").trim();
    if text::length(location) > LOCATION_MOST {
        return Err(invalid("location_too_long", "location must be 255 characters or less"));
    }
    let invited = form.sent("invitee_user_ids").map(|_| read_invited(form.texts("invitee_user_ids"))).transpose()?;
    let (title, description, location) = (title.to_owned(), description.to_owned(), location.to_owned());
    Ok(Fields { title, description, location, start, end, invited })
}

/// The ids in order, each once. Words that are no id are left out: an empty field means nobody.
fn read_invited(sent: &[String]) -> Result<Vec<i64>> {
    if sent.len() > INVITEES_MOST {
        return Err(invalid("too_many_invitees", "too many people: invite 200 at most"));
    }
    let mut ids: Vec<i64> = sent.iter().filter_map(|id| id.parse().ok()).filter(|id| *id > 0).collect();
    ids.sort_unstable();
    ids.dedup();
    Ok(ids)
}

/// The community must be locked, so nobody is banned between this check and the invitation.
pub(super) async fn check_invited(
    change: &mut PgConnection,
    community: i64,
    public: bool,
    invited: &[i64],
) -> Result<()> {
    let found = sqlx::query!(
        r#"SELECT count(*) AS "people!", count(b.user_id) AS "banned!", count(m.user_id) AS "members!"
        FROM users u
        LEFT JOIN community_bans b ON b.community_id = $1 AND b.user_id = u.user_id
        LEFT JOIN community_members m ON m.community_id = $1 AND m.user_id = u.user_id
        WHERE u.user_id = ANY($2) AND u.delete_after IS NULL"#,
        community,
        invited
    )
    .fetch_one(change)
    .await?;
    let all = invited.len() as i64;
    if found.people != all {
        return Err(invalid("invalid_invitee", "invalid invitee"));
    }
    if found.banned > 0 {
        return Err(invalid("invitee_banned", "invitee is banned from this community"));
    }
    if !public && found.members != all {
        return Err(invalid("invitee_not_member", "invitee is not a member of this community"));
    }
    Ok(())
}

/// Returns those who were not invited before.
pub(super) async fn invite(change: &mut PgConnection, event: i64, invited: &[i64]) -> Result<Vec<i64>> {
    Ok(sqlx::query_scalar!(
        "INSERT INTO community_event_invitees (community_event_id, user_id)
        SELECT $1, unnest($2::bigint[]) ON CONFLICT DO NOTHING RETURNING user_id",
        event,
        invited
    )
    .fetch_all(change)
    .await?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeDelta;

    #[test]
    fn times_of_a_date_field_are_those_of_jakarta() {
        let at = read_time("2027-01-08T18:30").unwrap();
        assert_eq!(text::event_time(at), "2027-01-08 18:30:00");
        assert_eq!(read_time("2027-01-08 18:30:00"), Some(at));
        assert_eq!(read_time("2027-01-08 19:30"), Some(at + TimeDelta::hours(1)));
        assert_eq!(read_time(""), None);
    }

    #[test]
    fn an_empty_field_invites_nobody() {
        let words = |sent: &[&str]| sent.iter().map(|word| (*word).to_owned()).collect::<Vec<_>>();
        assert!(read_invited(&words(&[""])).unwrap().is_empty());
        assert_eq!(read_invited(&words(&["3", "2", "3", "0"])).unwrap(), [2, 3]);
        assert!(read_invited(&words(&["1"; 201])).is_err());
    }
}
