use crate::{
    app::App,
    features::people::{self, following::found_by, person::FOUND},
    platform::error::Result,
};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Longer than the app keeps them (5 minutes), so its next question finds them. A follow, block or mute
/// drops them at once for both people. Only the bio and `mutual_count` can be this old.
const KEPT: Duration = Duration::from_secs(10 * 60);

pub(super) const NOT_ADMIN: &str = "u.role_id NOT IN (SELECT role_id FROM roles WHERE name = 'admin')";

/// Someone who was found, as the cache keeps them. Name, photo and faculty have their own copy.
#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub(super) struct Found {
    pub(super) id: i64,
    pub(super) bio: String,
    pub(super) is_following: bool,
    pub(super) follows_you: bool,
    pub(super) mutual_count: i64,
}

#[derive(Serialize)]
pub struct Person {
    #[serde(rename = "userId")]
    user_id: i64,
    user_profile_pic: String,
    username: String,
    name: String,
    bio: String,
    is_following: bool,
    follows_you: bool,
    faculty: String,
    mutual_count: i64,
}

pub(super) async fn answers(app: &App, found: Vec<Found>) -> Result<Vec<Person>> {
    let ids: Vec<i64> = found.iter().map(|found| found.id).collect();
    let people = people::load(app, &ids).await?;
    Ok(found
        .into_iter()
        .filter_map(|found| {
            // Someone who is leaving has no name.
            let person = people.get(&found.id).filter(|person| !person.username.is_empty())?;
            Some(Person {
                user_id: found.id,
                user_profile_pic: app.files.url(&person.avatar),
                username: person.username.clone(),
                name: person.name.clone(),
                bio: found.bio,
                is_following: found.is_following,
                follows_you: found.follows_you,
                faculty: person.faculty_name.clone().unwrap_or_default(),
                mutual_count: found.mutual_count,
            })
        })
        .collect())
}

/// A list of one viewer, from the cache or made now.
pub(super) async fn kept<F>(app: &App, viewer: i64, key: &str, read: impl FnOnce() -> F) -> Result<Vec<Found>>
where
    F: Future<Output = Result<Vec<Found>>>,
{
    app.cache.tagged(key, &[FOUND.to_owned(), found_by(viewer)], KEPT, read).await
}
