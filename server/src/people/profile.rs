//! Profiles, and the first visit in which a new student follows people.

use std::sync::LazyLock;

use axum::{
    Json, Router,
    extract::State,
    routing::{get, post},
};
use chrono::{DateTime, Months, NaiveDate, TimeDelta, Utc};
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};

use super::{forget, user_not_found};
use crate::{
    app::App,
    core::{
        error::{Error, Result, internal, invalid, refused_by},
        files::{Place, check_image},
        http::{Form, Me, Path},
        text,
    },
};

pub const BIO_MOST: usize = 160;
const NAME_WAIT: TimeDelta = TimeDelta::days(7);
const CAMPUS_WAIT: TimeDelta = TimeDelta::days(180);
/// How many people a new student is asked to follow. Fewer when the app has fewer.
const FOLLOW_FIRST: i64 = 5;

pub fn routes() -> Router<App> {
    Router::new()
        .route("/profile/me", get(mine).put(update))
        .route("/profile/me/onboarding/status", get(onboarding_status))
        .route("/profile/me/onboarding/complete", post(complete_onboarding))
        .route("/profile/{id}", get(of_user))
        .route("/profile/{id}/username-history", get(username_history))
}

// Rules -----------------------------------------------------------------------------------------

pub fn check_name(name: &str) -> Result<()> {
    match text::length(name) {
        0 => Err(invalid("name_required", "name is required")),
        1 => Err(invalid("name_too_short", "name must be at least 2 characters")),
        2..=50 => Ok(()),
        _ => Err(invalid("name_too_long", "name must be 50 characters or less")),
    }
}

pub fn check_username(username: &str) -> Result<()> {
    static LETTERS: LazyLock<Regex> = LazyLock::new(|| Regex::new("^[a-zA-Z0-9_]+$").unwrap());
    match text::length(username) {
        0 => Err(invalid("username_required", "username is required")),
        1..=2 => Err(invalid("username_too_short", "username must be at least 3 characters")),
        31.. => Err(invalid("username_too_long", "username must be 30 characters or less")),
        _ if !LETTERS.is_match(username) => {
            Err(invalid("username_letters", "username may only contain letters, numbers, and underscores"))
        }
        _ => Ok(()),
    }
}

pub fn check_bio(bio: &str) -> Result<()> {
    if text::length(bio) > BIO_MOST {
        return Err(invalid("bio_too_long", format!("bio must be {BIO_MOST} characters or less")));
    }
    Ok(())
}

pub fn check_birthday(day: NaiveDate) -> Result<()> {
    let today = Utc::now().with_timezone(&text::WIB).date_naive();
    if day > today {
        return Err(invalid("birthday_future", "birthday_date cannot be in the future"));
    }
    if day < NaiveDate::from_ymd_opt(1900, 1, 1).expect("a day") {
        return Err(invalid("birthday_too_old", "birthday_date is too long ago"));
    }
    if day > today - Months::new(17 * 12) {
        return Err(invalid("too_young", "you must be at least 17 years old"));
    }
    Ok(())
}

pub fn username_taken() -> Error {
    invalid("username_taken", "username already taken")
}

pub async fn check_faculty(app: &App, id: i64) -> Result<()> {
    let there = sqlx::query_scalar!(r#"SELECT EXISTS (SELECT 1 FROM faculties WHERE faculty_id = $1) AS "there!""#, id)
        .fetch_one(&app.read)
        .await?;
    if there { Ok(()) } else { Err(invalid("faculty_not_found", "faculty not found")) }
}

/// A campus that someone can study at. "All regions" is only for events.
pub async fn check_campus(app: &App, id: i64) -> Result<()> {
    let there = sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM faculty_locations WHERE id = $1 AND NOT is_all_regions) AS "there!""#,
        id
    )
    .fetch_one(&app.read)
    .await?;
    if there { Ok(()) } else { Err(invalid("campus_not_found", "faculty location not found")) }
}

// Reading ---------------------------------------------------------------------------------------

#[derive(Serialize)]
pub struct Faculty {
    pub faculty_id: i64,
    pub faculty_name: String,
}

#[derive(Serialize)]
struct Campus {
    id: i64,
    name: String,
    region: String,
}

/// The email address, the birthday, the gender and the waiting times are only for the person themselves.
#[derive(Default, Serialize)]
struct Profile {
    user_id: i64,
    name: String,
    username: String,
    email: String,
    gender: String,
    birthday_date: String,
    bio: String,
    avatar_url: String,
    banner_url: String,
    follower_count: i32,
    following_count: i32,
    is_following: bool,
    is_blocked: bool,
    follows_you: bool,
    followed_by: Vec<String>,
    is_private: bool,
    is_muted: bool,
    onboarding_completed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    faculty: Option<Faculty>,
    #[serde(skip_serializing_if = "Option::is_none")]
    faculty_location: Option<Campus>,
    created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    name_change_available_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    username_change_available_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    faculty_location_change_available_at: Option<String>,
}

async fn mine(State(app): State<App>, me: Me) -> Result<Json<Profile>> {
    Ok(Json(read(&app, me.id, me.id).await?))
}

async fn of_user(State(app): State<App>, me: Me, Path(user): Path<i64>) -> Result<Json<Profile>> {
    Ok(Json(read(&app, me.id, user).await?))
}

async fn read(app: &App, viewer: i64, user: i64) -> Result<Profile> {
    let row = sqlx::query!(
        r#"SELECT u.name, u.user_name, u.email, u.is_private, u.follower_count, u.following_count,
            u.onboarding_completed, u.created_at, p.gender, p.birthday_date, p.bio, p.avatar_object_name,
            p.banner_object_name, f.faculty_id AS "faculty_id?", f.faculty_name AS "faculty_name?",
            l.id AS "campus_id?", l.name AS "campus_name?", l.region AS "campus_region?",
            EXISTS (SELECT 1 FROM follows WHERE follower_id = $1 AND following_id = $2) AS "is_following!",
            EXISTS (SELECT 1 FROM follows WHERE follower_id = $2 AND following_id = $1) AS "follows_you!",
            EXISTS (SELECT 1 FROM user_blocks WHERE blocker_id = $1 AND blocked_id = $2) AS "is_blocked!",
            EXISTS (SELECT 1 FROM user_blocks WHERE blocker_id = $2 AND blocked_id = $1) AS "blocks_viewer!",
            EXISTS (SELECT 1 FROM user_mutes WHERE user_id = $1 AND muted_user_id = $2) AS "is_muted!",
            ARRAY(SELECT friend.user_name FROM follows them
                JOIN follows mine ON mine.following_id = them.follower_id AND mine.follower_id = $1
                JOIN users friend ON friend.user_id = them.follower_id
                WHERE $1 <> $2 AND them.following_id = $2 AND them.follower_id <> $1 AND friend.delete_after IS NULL
                ORDER BY them.created_at DESC LIMIT 2) AS "followed_by!: Vec<String>"
        FROM users u
        JOIN user_profiles p ON p.user_id = u.user_id
        LEFT JOIN faculties f ON f.faculty_id = u.faculty_id
        LEFT JOIN faculty_locations l ON l.id = p.faculty_location_id
        WHERE u.user_id = $2 AND u.delete_after IS NULL"#,
        viewer,
        user
    )
    .fetch_optional(&app.read)
    .await?
    .ok_or_else(user_not_found)?;
    let shell = Profile {
        user_id: user,
        name: row.name,
        username: row.user_name,
        avatar_url: app.files.url(&row.avatar_object_name),
        is_blocked: row.is_blocked,
        created_at: text::time(row.created_at),
        ..Profile::default()
    };
    if row.is_blocked {
        return Ok(shell);
    }
    // Someone who blocked the viewer looks the same as an account that does not exist.
    if row.blocks_viewer {
        return Err(user_not_found());
    }
    let mut profile = Profile {
        bio: row.bio,
        banner_url: app.files.url(&row.banner_object_name),
        follower_count: row.follower_count,
        following_count: row.following_count,
        is_following: row.is_following,
        follows_you: row.follows_you,
        followed_by: row.followed_by,
        is_private: row.is_private,
        is_muted: row.is_muted,
        faculty: row
            .faculty_id
            .zip(row.faculty_name)
            .map(|(faculty_id, faculty_name)| Faculty { faculty_id, faculty_name }),
        faculty_location: row.campus_id.map(|id| Campus {
            id,
            name: row.campus_name.unwrap_or_default(),
            region: row.campus_region.unwrap_or_default(),
        }),
        ..shell
    };
    if viewer == user {
        let waits = Waits::read(app, user).await?;
        profile.email = row.email;
        profile.gender = row.gender;
        profile.birthday_date = row.birthday_date.map(|day| day.to_string()).unwrap_or_default();
        profile.onboarding_completed = row.onboarding_completed;
        profile.name_change_available_at = waits.name.map(text::time);
        profile.username_change_available_at = waits.username.map(text::time);
        profile.faculty_location_change_available_at = waits.campus.map(text::time);
    }
    Ok(profile)
}

/// When a field can change again. None when it can change now.
#[derive(Default)]
struct Waits {
    name: Option<DateTime<Utc>>,
    username: Option<DateTime<Utc>>,
    campus: Option<DateTime<Utc>>,
}

impl Waits {
    async fn read(app: &App, user: i64) -> Result<Self> {
        let last = sqlx::query!(
            r#"SELECT field, max(changed_at) AS "at!" FROM profile_field_changes WHERE user_id = $1 GROUP BY field"#,
            user
        )
        .fetch_all(&app.write)
        .await?;
        let mut waits = Self::default();
        for change in last {
            let (place, wait) = match change.field.as_str() {
                "name" => (&mut waits.name, NAME_WAIT),
                "username" => (&mut waits.username, NAME_WAIT),
                _ => (&mut waits.campus, CAMPUS_WAIT),
            };
            *place = Some(change.at + wait).filter(|again| *again > Utc::now());
        }
        Ok(waits)
    }
}

async fn username_history(State(app): State<App>, me: Me, Path(user): Path<i64>) -> Result<Json<Value>> {
    let tie = super::tie(&app, me.id, user).await?;
    if tie.blocked {
        return Err(user_not_found());
    }
    let changes = sqlx::query!(
        "SELECT old_value, new_value, changed_at FROM profile_field_changes
        WHERE user_id = $1 AND field = 'username' ORDER BY changed_at DESC",
        user
    )
    .fetch_all(&app.read)
    .await?;
    let changes: Vec<Value> = changes
        .into_iter()
        .map(|change| {
            json!({
                "old_username": change.old_value,
                "new_username": change.new_value,
                "changed_at": text::time(change.changed_at),
            })
        })
        .collect();
    Ok(Json(json!({ "count": changes.len(), "changes": changes })))
}

// Changing --------------------------------------------------------------------------------------

fn wait_for(code: &'static str, rule: &str, again: DateTime<Utc>) -> Error {
    invalid(code, format!("{rule}; try again on {}", text::day_in_words(again))).with("again_at", text::time(again))
}

async fn update(State(app): State<App>, me: Me, form: Form) -> Result<Json<Value>> {
    // Everything is checked before anything is saved.
    let now = sqlx::query!(
        "SELECT u.name, u.user_name, p.faculty_location_id FROM users u JOIN user_profiles p ON p.user_id = u.user_id
        WHERE u.user_id = $1",
        me.id
    )
    .fetch_optional(&app.write)
    .await?
    .ok_or_else(user_not_found)?;
    let waits = Waits::read(&app, me.id).await?;

    let name = Some(form.text("name").trim()).filter(|name| !name.is_empty() && *name != now.name);
    if let Some(name) = name {
        check_name(name)?;
        if let Some(again) = waits.name {
            return Err(wait_for("name_wait", "display name can only be changed once every 7 days", again));
        }
    }
    let username = Some(form.text("username").trim()).filter(|name| !name.is_empty() && *name != now.user_name);
    if let Some(username) = username {
        check_username(username)?;
        if let Some(again) = waits.username {
            return Err(wait_for("username_wait", "username can only be changed once every 7 days", again));
        }
    }
    let campus = form.number("faculty_location_id")?.filter(|id| Some(*id) != now.faculty_location_id);
    if let Some(campus) = campus {
        check_campus(&app, campus).await?;
        if let Some(again) = waits.campus {
            return Err(wait_for("campus_wait", "campus can only be changed once every 6 months", again));
        }
    }
    let faculty = form.number("faculty_id")?;
    if let Some(faculty) = faculty {
        check_faculty(&app, faculty).await?;
    }
    // An empty bio clears it, so what counts is that the field was sent.
    let bio = form.sent("bio").map(str::trim);
    check_bio(bio.unwrap_or_default())?;
    let clear_birthday = form.text("clear_birthday") == "true";
    let birthday = match form.text("birthday_date") {
        day if clear_birthday || day.is_empty() => None,
        day => Some(text::read_date(day, "birthday_date")?),
    };
    if let Some(day) = birthday {
        check_birthday(day)?;
    }

    // None keeps the picture and an empty name takes it away.
    let mut pictures = [None, None];
    let fields = [("avatar", "clear_avatar", Place::Avatar), ("banner", "clear_banner", Place::Banner)];
    for (field, clear, _) in fields {
        if let Some(file) = form.file(field) {
            if form.text(clear) == "true" {
                return Err(invalid("bad_request", format!("cannot upload {field} and {clear} simultaneously")));
            }
            check_image(file)?;
        }
    }
    let mut stored = Vec::new();
    for ((field, clear, place), picture) in fields.into_iter().zip(&mut pictures) {
        if let Some(file) = form.file(field) {
            match app.files.store(place, file).await {
                Ok(name) => {
                    stored.push(name.clone());
                    *picture = Some(name);
                }
                Err(error) => {
                    app.files.drop(&stored).await;
                    return Err(error);
                }
            }
        } else if form.text(clear) == "true" {
            *picture = Some(String::new());
        }
    }
    let [avatar, banner] = pictures;

    let save = async {
        let mut change = app.write.begin().await?;
        sqlx::query!(
            "UPDATE users SET name = COALESCE($2, name), user_name = COALESCE($3, user_name),
                faculty_id = COALESCE($4, faculty_id), updated_at = now() WHERE user_id = $1",
            me.id,
            name,
            username,
            faculty
        )
        .execute(&mut *change)
        .await?;
        sqlx::query!(
            "UPDATE user_profiles SET bio = COALESCE($2, bio),
                birthday_date = CASE WHEN $3 THEN NULL ELSE COALESCE($4, birthday_date) END,
                faculty_location_id = COALESCE($5, faculty_location_id),
                avatar_object_name = COALESCE($6, avatar_object_name),
                banner_object_name = COALESCE($7, banner_object_name), updated_at = now() WHERE user_id = $1",
            me.id,
            bio,
            clear_birthday,
            birthday,
            campus,
            avatar,
            banner
        )
        .execute(&mut *change)
        .await?;
        let campus = campus.map(|id| id.to_string());
        let old_campus = now.faculty_location_id.map(|id| id.to_string()).unwrap_or_default();
        for (field, old, new) in [
            ("name", &now.name, name),
            ("username", &now.user_name, username),
            ("faculty_location", &old_campus, campus.as_deref()),
        ] {
            if let Some(new) = new {
                sqlx::query!(
                    "INSERT INTO profile_field_changes (user_id, field, old_value, new_value) VALUES ($1, $2, $3, $4)",
                    me.id,
                    field,
                    old,
                    new
                )
                .execute(&mut *change)
                .await?;
            }
        }
        change.commit().await
    };
    if let Err(error) = save.await {
        app.files.drop(&stored).await;
        return Err(match refused_by(&error) {
            Some("uq_users_user_name") => username_taken(),
            _ => internal(error),
        });
    }
    forget(&app, me.id).await;
    app.cache.forget_tags(&[super::follows::found_by(me.id)]).await;
    if let Some(avatar) = avatar {
        show_new_photo(&app, me.id, &avatar).await?;
    }
    Ok(Json(json!({ "message": "profile updated successfully" })))
}

/// People with an open chat see the new photo at once.
async fn show_new_photo(app: &App, user: i64, avatar: &str) -> Result<()> {
    let mut people = sqlx::query_scalar!(
        "SELECT other.user_id FROM chat_room_members mine
        JOIN chat_rooms r ON r.room_id = mine.room_id AND r.type = 'private'
        JOIN chat_room_members other ON other.room_id = mine.room_id AND other.user_id <> $1
        WHERE mine.user_id = $1",
        user
    )
    .fetch_all(&app.read)
    .await?;
    people.push(user);
    let news = json!({ "user_id": user, "avatar_url": app.files.url(avatar) });
    app.live.send(&people, "user:profile_updated", news).await;
    Ok(())
}

// The first visit -------------------------------------------------------------------------------

struct Onboarding {
    done: bool,
    required: i64,
    /// Also counts private accounts that still have to answer, so nobody gets stuck on them.
    following: i64,
}

async fn onboarding(app: &App, me: i64) -> Result<Onboarding> {
    let row = sqlx::query!(
        r#"SELECT onboarding_completed, following_count
                + (SELECT count(*) FROM follow_requests WHERE requester_id = $1) AS "following!",
            (SELECT count(*) FROM (SELECT 1 FROM users u JOIN roles r ON r.role_id = u.role_id
                WHERE r.name <> 'admin' AND u.user_id <> $1 AND u.delete_after IS NULL LIMIT $2) others) AS "required!"
        FROM users WHERE user_id = $1"#,
        me,
        FOLLOW_FIRST
    )
    .fetch_optional(&app.write)
    .await?
    .ok_or_else(user_not_found)?;
    Ok(Onboarding { done: row.onboarding_completed, required: row.required, following: row.following })
}

async fn onboarding_status(State(app): State<App>, me: Me) -> Result<Json<Value>> {
    let now = onboarding(&app, me.id).await?;
    Ok(Json(json!({ "required_follows": now.required, "following_count": now.following })))
}

async fn complete_onboarding(State(app): State<App>, me: Me) -> Result<Json<Value>> {
    let now = onboarding(&app, me.id).await?;
    if !now.done {
        if now.following < now.required {
            return Err(invalid("follow_more", format!("must follow at least {} people to continue", now.required))
                .with("required", now.required));
        }
        sqlx::query!("UPDATE users SET onboarding_completed = true WHERE user_id = $1", me.id)
            .execute(&app.write)
            .await?;
    }
    Ok(Json(json!({ "message": "onboarding completed successfully" })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_birthdays_follow_the_rules() {
        assert!(check_name("Al").is_ok() && check_name("A").is_err() && check_name(&"a".repeat(51)).is_err());
        for (name, ok) in [("abc", true), ("ab", false), ("a_b9", true), ("a b c", false), ("a.bc", false)] {
            assert_eq!(check_username(name).is_ok(), ok, "{name}");
        }
        assert!(check_username(&"a".repeat(31)).is_err());
        let today = Utc::now().with_timezone(&text::WIB).date_naive();
        assert!(check_birthday(today + TimeDelta::days(1)).unwrap_err().is("birthday_future"));
        assert!(check_birthday(today - Months::new(16 * 12)).unwrap_err().is("too_young"));
        assert!(check_birthday(today - Months::new(17 * 12)).is_ok());
        assert!(check_birthday(NaiveDate::from_ymd_opt(1899, 12, 31).unwrap()).unwrap_err().is("birthday_too_old"));
    }
}
