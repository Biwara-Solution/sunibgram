use super::person::user_not_found;
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Path},
        text,
    },
};
use axum::{Json, extract::State};
use chrono::{DateTime, TimeDelta, Utc};
use serde::Serialize;

const NAME_WAIT: TimeDelta = TimeDelta::days(7);

const CAMPUS_WAIT: TimeDelta = TimeDelta::days(180);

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
pub(super) struct Profile {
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

pub(super) async fn mine(State(app): State<App>, me: Me) -> Result<Json<Profile>> {
    Ok(Json(read(&app, me.id, me.id).await?))
}

pub(super) async fn of_user(State(app): State<App>, me: Me, Path(user): Path<i64>) -> Result<Json<Profile>> {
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
pub(super) struct Waits {
    pub(super) name: Option<DateTime<Utc>>,
    pub(super) username: Option<DateTime<Utc>>,
    pub(super) campus: Option<DateTime<Utc>>,
}

impl Waits {
    pub(super) async fn read(app: &App, user: i64) -> Result<Self> {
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
