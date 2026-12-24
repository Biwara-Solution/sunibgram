use super::rules::email_taken;
use crate::{
    app::App,
    features::people::rules::username_taken,
    platform::error::{Result, refused_by},
};
use chrono::NaiveDate;
use sqlx::PgConnection;

pub(super) async fn has_username(app: &App, username: &str) -> Result<bool> {
    Ok(sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM users WHERE lower(user_name) = lower($1)) AS "there!""#,
        username
    )
    .fetch_one(&app.write)
    .await?)
}

pub async fn has_email(app: &App, email: &str) -> Result<bool> {
    Ok(sqlx::query_scalar!(r#"SELECT EXISTS (SELECT 1 FROM users WHERE email = $1) AS "there!""#, email)
        .fetch_one(&app.write)
        .await?)
}

/// What a new account starts with.
#[derive(Default)]
pub struct NewAccount<'a> {
    pub name: &'a str,
    pub username: &'a str,
    pub email: &'a str,
    /// Hashed.
    pub password: &'a str,
    pub role: &'a str,
    pub faculty: Option<i64>,
    pub campus: Option<i64>,
    pub gender: Option<&'a str>,
    pub birthday: Option<NaiveDate>,
    pub bio: &'a str,
    pub avatar: &'a str,
    pub banner: &'a str,
    pub onboarded: bool,
}

/// Every account has a profile and settings, so no query has to think about one without.
pub async fn add_account(db: &mut PgConnection, new: &NewAccount<'_>) -> Result<i64> {
    let added = sqlx::query_scalar!(
        r#"WITH person AS (
            INSERT INTO users (name, user_name, email, password, role_id, faculty_id, terms_accepted, onboarding_completed)
            SELECT $1, $2, $3, $4, role_id, $6, true, $13 FROM roles WHERE name = $5
            RETURNING user_id
        ), profile AS (
            INSERT INTO user_profiles
                (user_id, faculty_location_id, gender, birthday_date, bio, avatar_object_name, banner_object_name)
            SELECT user_id, $7, $8, $9, $10, $11, $12 FROM person
        ), settings AS (
            INSERT INTO user_settings (user_id) SELECT user_id FROM person
        )
        SELECT user_id AS "user_id!" FROM person"#,
        new.name,
        new.username,
        new.email,
        new.password,
        new.role,
        new.faculty,
        new.campus,
        new.gender.unwrap_or("prefer_not_to_say"),
        new.birthday,
        new.bio,
        new.avatar,
        new.banner,
        new.onboarded
    )
    .fetch_one(db)
    .await;
    added.map_err(|error| match refused_by(&error) {
        Some("uq_users_email") => email_taken(),
        Some("uq_users_user_name") => username_taken(),
        _ => error.into(),
    })
}
