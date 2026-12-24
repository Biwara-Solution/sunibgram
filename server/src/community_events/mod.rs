//! Events inside a community. Its admins make them and invite people. Only the admins and those who are
//! invited see an event, comment on it and react to it.

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post, put},
};
use chrono::{DateTime, NaiveDateTime, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;

use crate::{
    activity::{self, Kind},
    app::App,
    communities::{community_not_found, lock, require_admin},
    core::{
        error::{Error, Result, forbidden, invalid, not_found},
        files::{Place, check_image},
        http::{Form, Json as Body, Me, Path, Query},
        text,
    },
    people::{
        self,
        blocks::{NextPage, PageCursor},
    },
};

mod comments;

const TITLE_MOST: usize = 255;
const DESCRIPTION_MOST: usize = 2000;
const LOCATION_MOST: usize = 255;
const INVITEES_MOST: usize = 200;
const EMOJI_MOST: usize = 16;

pub fn routes() -> Router<App> {
    Router::new()
        .route("/communities/{id}/community-events", post(create).get(list))
        .route("/community-events/{id}", get(one).put(update).delete(delete))
        .route("/community-events/{id}/reaction", put(react))
        .merge(comments::routes())
}

fn event_not_found() -> Error {
    not_found("event_not_found", "community event not found")
}

/// The same check as in the communities, with words about events.
async fn only_admins(app: &App, community: i64, me: i64, message: &str) -> Result<()> {
    require_admin(&mut *app.write.acquire().await?, community, me).await.map_err(|error| {
        match error.is("community_admins_only") {
            true => forbidden("community_admins_only", message),
            false => error,
        }
    })
}

/// What one person is to an event.
struct Access {
    community_id: i64,
    admin: bool,
    /// An admin of the community, or invited. An invitation ends when the person is banned, or is no longer
    /// a member of a private community.
    sees: bool,
}

async fn access(app: &App, event: i64, me: i64) -> Result<Access> {
    let found = sqlx::query!(
        r#"SELECT e.community_id,
            EXISTS (SELECT 1 FROM community_members m
                WHERE m.community_id = e.community_id AND m.user_id = $2 AND m.role = 'ADMIN') AS "admin!",
            EXISTS (SELECT 1 FROM community_event_invitees i WHERE i.community_event_id = e.id AND i.user_id = $2)
                AND NOT EXISTS (SELECT 1 FROM community_bans b
                    WHERE b.community_id = e.community_id AND b.user_id = $2)
                AND (c.visibility = 'PUBLIC' OR EXISTS (SELECT 1 FROM community_members m
                    WHERE m.community_id = e.community_id AND m.user_id = $2)) AS "invited!"
        FROM community_events e JOIN communities c ON c.community_id = e.community_id
        WHERE e.id = $1"#,
        event,
        me
    )
    .fetch_optional(&app.read)
    .await?
    .ok_or_else(event_not_found)?;
    Ok(Access { community_id: found.community_id, admin: found.admin, sees: found.admin || found.invited })
}

// Reading the form ------------------------------------------------------------------------------

struct Fields {
    title: String,
    description: String,
    location: String,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    /// None when the form does not mention the invited people at all.
    invited: Option<Vec<i64>>,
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

fn read_fields(form: &Form) -> Result<Fields> {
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
async fn check_invited(change: &mut PgConnection, community: i64, public: bool, invited: &[i64]) -> Result<()> {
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
async fn invite(change: &mut PgConnection, event: i64, invited: &[i64]) -> Result<Vec<i64>> {
    Ok(sqlx::query_scalar!(
        "INSERT INTO community_event_invitees (community_event_id, user_id)
        SELECT $1, unnest($2::bigint[]) ON CONFLICT DO NOTHING RETURNING user_id",
        event,
        invited
    )
    .fetch_all(change)
    .await?)
}

// Making and changing ---------------------------------------------------------------------------

async fn create(State(app): State<App>, me: Me, Path(community): Path<i64>, form: Form) -> Result<Response> {
    let fields = read_fields(&form)?;
    only_admins(&app, community, me.id, "forbidden: only community admins can create events").await?;
    let banner = form.file("banner");
    banner.map(check_image).transpose()?;
    let banner = match banner {
        Some(file) => app.files.store(Place::CommunityEventBanner, file).await?,
        None => String::new(),
    };
    let invited = fields.invited.as_deref().unwrap_or_default();
    let saving = async {
        let mut change = app.write.begin().await?;
        let public = lock(&mut change, community).await?;
        require_admin(&mut change, community, me.id).await?;
        check_invited(&mut change, community, public, invited).await?;
        let id = sqlx::query_scalar!(
            "INSERT INTO community_events
                (community_id, created_by_user_id, title, description, location, start_time, end_time, banner_object_name)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id",
            community,
            me.id,
            fields.title,
            fields.description,
            fields.location,
            fields.start,
            fields.end,
            banner
        )
        .fetch_one(&mut *change)
        .await?;
        let added = invite(&mut change, id, invited).await?;
        change.commit().await?;
        Ok::<(i64, Vec<i64>), Error>((id, added))
    };
    let (id, added) = match saving.await {
        Ok(saved) => saved,
        Err(error) => {
            if !banner.is_empty() {
                app.files.drop(&[banner]).await;
            }
            return Err(error);
        }
    };
    activity::tell(&app, Kind::CommunityEventInvite, me.id, id, added);
    // The event is saved. An error now would make the app send it again.
    Ok(match detail(&app, me.id, id).await {
        Ok(event) => (StatusCode::CREATED, Json(event)).into_response(),
        Err(_) => {
            (StatusCode::CREATED, Json(json!({ "message": "event created successfully", "id": id }))).into_response()
        }
    })
}

async fn update(State(app): State<App>, me: Me, Path(id): Path<i64>, form: Form) -> Result<Json<Event>> {
    let fields = read_fields(&form)?;
    let community = access(&app, id, me.id).await?.community_id;
    only_admins(&app, community, me.id, "forbidden: only community admins can edit events").await?;
    let banner = form.file("banner");
    banner.map(check_image).transpose()?;
    let banner = match banner {
        Some(file) => Some(app.files.store(Place::CommunityEventBanner, file).await?),
        None => None,
    };
    let clear = form.text("clear_banner").eq_ignore_ascii_case("true");
    let saving = async {
        let mut change = app.write.begin().await?;
        let public = lock(&mut change, community).await?;
        require_admin(&mut change, community, me.id).await?;
        if let Some(invited) = &fields.invited {
            check_invited(&mut change, community, public, invited).await?;
        }
        let changed = sqlx::query!(
            "UPDATE community_events SET title = $2, description = $3, location = $4, start_time = $5,
                end_time = $6, banner_object_name = COALESCE($7, banner_object_name), updated_at = now()
            WHERE id = $1",
            id,
            fields.title,
            fields.description,
            fields.location,
            fields.start,
            fields.end,
            banner.as_deref().or(clear.then_some(""))
        )
        .execute(&mut *change)
        .await?;
        if changed.rows_affected() == 0 {
            return Err(event_not_found());
        }
        let mut added = Vec::new();
        if let Some(invited) = &fields.invited {
            sqlx::query!(
                "DELETE FROM community_event_invitees WHERE community_event_id = $1 AND user_id <> ALL($2)",
                id,
                invited
            )
            .execute(&mut *change)
            .await?;
            // Nobody keeps a notice about an invitation that was taken back.
            sqlx::query!(
                "DELETE FROM notifications
                WHERE type = $1 AND reference_id = $2 AND recipient_user_id <> ALL($3)",
                Kind::CommunityEventInvite.name(),
                id,
                invited
            )
            .execute(&mut *change)
            .await?;
            added = invite(&mut change, id, invited).await?;
        }
        change.commit().await?;
        Ok::<Vec<i64>, Error>(added)
    };
    let added = match saving.await {
        Ok(added) => added,
        Err(error) => {
            if let Some(banner) = banner {
                app.files.drop(&[banner]).await;
            }
            return Err(error);
        }
    };
    activity::tell(&app, Kind::CommunityEventInvite, me.id, id, added);
    Ok(Json(detail(&app, me.id, id).await?))
}

async fn delete(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let community = access(&app, id, me.id).await?.community_id;
    only_admins(&app, community, me.id, "forbidden: only community admins can delete events").await?;
    sqlx::query!("DELETE FROM community_events WHERE id = $1", id).execute(&app.write).await?;
    Ok(Json(json!({ "message": "event deleted successfully" })))
}

// Reading ---------------------------------------------------------------------------------------

#[derive(Serialize)]
struct Author {
    user_id: i64,
    username: String,
    name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    avatar_url: String,
}

fn author(app: &App, people: &std::collections::HashMap<i64, people::Person>, id: i64) -> Author {
    let view = people.get(&id).map(|person| person.view(app)).unwrap_or_default();
    Author { user_id: id, username: view.username, name: view.name, avatar_url: view.avatar_url }
}

#[derive(Serialize)]
struct Reaction {
    emoji: String,
    count: i64,
}

#[derive(Serialize)]
struct Event {
    id: i64,
    community_id: i64,
    created_by: Author,
    title: String,
    description: String,
    location: String,
    start_time: String,
    end_time: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    banner_url: String,
    invitees: Vec<Author>,
    reaction_summary: Vec<Reaction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    my_reaction: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pinned_comment: Option<comments::Comment>,
    comment_count: i32,
    is_admin: bool,
}

async fn detail(app: &App, me: i64, id: i64) -> Result<Event> {
    let access = access(app, id, me).await?;
    if !access.sees {
        return Err(forbidden("event_hidden", "forbidden: you cannot view this event"));
    }
    let event = sqlx::query!(
        r#"SELECT created_by_user_id, title, description, location, start_time, end_time, banner_object_name,
            pinned_comment_id, comment_count,
            (SELECT emoji FROM community_event_reactions r WHERE r.community_event_id = e.id AND r.user_id = $2)
                AS "mine?"
        FROM community_events e WHERE id = $1"#,
        id,
        me
    )
    .fetch_optional(&app.read)
    .await?
    .ok_or_else(event_not_found)?;
    let invited = sqlx::query_scalar!(
        "SELECT i.user_id FROM community_event_invitees i
        JOIN users u ON u.user_id = i.user_id AND u.delete_after IS NULL
        JOIN community_events e ON e.id = i.community_event_id
        JOIN communities c ON c.community_id = e.community_id
        WHERE i.community_event_id = $1
            AND NOT EXISTS (SELECT 1 FROM community_bans b
                WHERE b.community_id = e.community_id AND b.user_id = i.user_id)
            AND (c.visibility = 'PUBLIC' OR EXISTS (SELECT 1 FROM community_members m
                WHERE m.community_id = e.community_id AND m.user_id = i.user_id))
        ORDER BY i.created_at, i.user_id LIMIT 200",
        id
    )
    .fetch_all(&app.read)
    .await?;
    let reactions = sqlx::query_as!(
        Reaction,
        r#"SELECT emoji, count(*) AS "count!" FROM community_event_reactions WHERE community_event_id = $1
        GROUP BY emoji ORDER BY count(*) DESC, emoji"#,
        id
    )
    .fetch_all(&app.read)
    .await?;
    let pinned = match event.pinned_comment_id {
        Some(comment) => comments::find(app, id, comment).await?,
        None => None,
    };
    let mut ids = invited.clone();
    ids.push(event.created_by_user_id);
    let people = people::load(app, &ids).await?;
    Ok(Event {
        id,
        community_id: access.community_id,
        created_by: author(app, &people, event.created_by_user_id),
        title: event.title,
        description: event.description,
        location: event.location,
        start_time: text::event_time(event.start_time),
        end_time: text::event_time(event.end_time),
        banner_url: app.files.url(&event.banner_object_name),
        invitees: invited.iter().map(|id| author(app, &people, *id)).collect(),
        reaction_summary: reactions,
        my_reaction: event.mine,
        pinned_comment: pinned,
        comment_count: event.comment_count,
        is_admin: access.admin,
    })
}

async fn one(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Event>> {
    Ok(Json(detail(&app, me.id, id).await?))
}

#[derive(Serialize)]
struct Line {
    id: i64,
    title: String,
    location: String,
    start_time: String,
    end_time: String,
}

#[derive(Serialize)]
struct Lines {
    data: Vec<Line>,
    meta: NextPage,
}

/// What is still to come, the next one first. Then what has ended, the newest first.
async fn list(
    State(app): State<App>,
    me: Me,
    Path(community): Path<i64>,
    Query(at): Query<PageCursor>,
) -> Result<Json<Lines>> {
    let viewer = sqlx::query!(
        r#"SELECT c.visibility = 'PUBLIC' AS "public!", m.user_id IS NOT NULL AS "member!",
            COALESCE(m.role = 'ADMIN', false) AS "admin!",
            EXISTS (SELECT 1 FROM community_bans b WHERE b.community_id = c.community_id AND b.user_id = $2)
                AS "banned!"
        FROM communities c LEFT JOIN community_members m ON m.community_id = c.community_id AND m.user_id = $2
        WHERE c.community_id = $1"#,
        community,
        me.id
    )
    .fetch_optional(&app.read)
    .await?
    .ok_or_else(community_not_found)?;
    let welcome = !viewer.banned && (viewer.public || viewer.member);
    let found = sqlx::query!(
        "SELECT e.id, e.title, e.location, e.start_time, e.end_time FROM community_events e
        WHERE e.community_id = $1 AND ($3 OR $4 AND EXISTS (SELECT 1 FROM community_event_invitees i
            WHERE i.community_event_id = e.id AND i.user_id = $2))
        ORDER BY e.end_time < now(),
            CASE WHEN e.end_time < now() THEN -extract(epoch FROM e.start_time)
                ELSE extract(epoch FROM e.start_time) END,
            e.id
        LIMIT $5 OFFSET $6",
        community,
        me.id,
        viewer.admin,
        welcome,
        at.limit(),
        at.offset()
    )
    .fetch_all(&app.read)
    .await?;
    let meta = at.next(found.len());
    let data = found.into_iter().map(|event| Line {
        id: event.id,
        title: event.title,
        location: event.location,
        start_time: text::event_time(event.start_time),
        end_time: text::event_time(event.end_time),
    });
    Ok(Json(Lines { data: data.collect(), meta }))
}

// Reactions -------------------------------------------------------------------------------------

#[derive(Deserialize)]
struct Emoji {
    #[serde(default)]
    emoji: String,
}

fn check_emoji(emoji: &str) -> Result<&str> {
    let emoji = emoji.trim();
    if emoji.is_empty() {
        return Err(invalid("emoji_required", "emoji is required"));
    }
    if text::length(emoji) > EMOJI_MOST {
        return Err(invalid("emoji_invalid", "emoji is invalid"));
    }
    Ok(emoji)
}

/// One reaction for each person. The same emoji again takes it back.
async fn react(State(app): State<App>, me: Me, Path(id): Path<i64>, Body(sent): Body<Emoji>) -> Result<Json<Value>> {
    let emoji = check_emoji(&sent.emoji)?;
    if !access(&app, id, me.id).await?.sees {
        return Err(forbidden("event_hidden", "forbidden: you cannot react to this event"));
    }
    let taken = sqlx::query!(
        "DELETE FROM community_event_reactions WHERE community_event_id = $1 AND user_id = $2 AND emoji = $3",
        id,
        me.id,
        emoji
    )
    .execute(&app.write)
    .await?;
    if taken.rows_affected() > 0 {
        return Ok(Json(json!({ "my_reaction": "" })));
    }
    sqlx::query!(
        "INSERT INTO community_event_reactions (community_event_id, user_id, emoji) VALUES ($1, $2, $3)
        ON CONFLICT (community_event_id, user_id) DO UPDATE SET emoji = EXCLUDED.emoji",
        id,
        me.id,
        emoji
    )
    .execute(&app.write)
    .await?;
    Ok(Json(json!({ "my_reaction": emoji })))
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;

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

    #[test]
    fn an_emoji_is_short() {
        assert_eq!(check_emoji(" 👍 ").unwrap(), "👍");
        assert!(check_emoji("").is_err());
        assert!(check_emoji(&"a".repeat(17)).is_err());
    }
}
