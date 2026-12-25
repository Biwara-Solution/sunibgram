use crate::{
    app::App,
    platform::{
        cache::{USUAL, found},
        error::{Error, Result, not_found},
    },
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// What a list shows of someone.
#[derive(Clone, Serialize, Deserialize)]
pub struct Person {
    pub id: i64,
    pub name: String,
    pub username: String,
    /// The name of the file.
    pub avatar: String,
    pub faculty_id: Option<i64>,
    pub faculty_name: Option<String>,
}

#[derive(Clone, Default, Serialize)]
pub struct PersonView {
    pub user_id: i64,
    pub name: String,
    pub username: String,
    pub avatar_url: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub faculty_name: String,
}

#[derive(Serialize)]
pub struct FollowView {
    #[serde(flatten)]
    pub person: PersonView,
    pub is_following: bool,
    pub follows_you: bool,
}

impl Person {
    pub fn view(&self, app: &App) -> PersonView {
        PersonView {
            user_id: self.id,
            name: self.name.clone(),
            username: self.username.clone(),
            avatar_url: app.files.url(&self.avatar),
            faculty_name: self.faculty_name.clone().unwrap_or_default(),
        }
    }
}

/// The tag of every cached list of people. It is forgotten when someone leaves or comes back.
pub const FOUND: &str = "people:found";

fn key(id: i64) -> String {
    format!("person:{id}")
}

/// The people with these ids. The name of someone who is leaving stays empty.
pub async fn load(app: &App, ids: &[i64]) -> Result<HashMap<i64, Person>> {
    let mut ids = ids.to_vec();
    ids.sort_unstable();
    ids.dedup();
    let (copies, ticket) = app.cache.look::<Person>(&ids.iter().map(|id| key(*id)).collect::<Vec<_>>()).await;
    let mut people = found(&ids, copies);
    let missing: Vec<i64> = ids.into_iter().filter(|id| !people.contains_key(id)).collect();
    if !missing.is_empty() {
        let read = sqlx::query_as!(
            Person,
            r#"SELECT u.user_id AS "id!",
                CASE WHEN u.delete_after IS NULL THEN u.name ELSE '' END AS "name!",
                CASE WHEN u.delete_after IS NULL THEN u.user_name ELSE '' END AS "username!",
                CASE WHEN u.delete_after IS NULL THEN COALESCE(p.avatar_object_name, '') ELSE '' END AS "avatar!",
                u.faculty_id, f.faculty_name AS "faculty_name?"
            FROM users u
            LEFT JOIN user_profiles p ON p.user_id = u.user_id
            LEFT JOIN faculties f ON f.faculty_id = u.faculty_id
            WHERE u.user_id = ANY($1)"#,
            &missing
        )
        .fetch_all(&app.read)
        .await?;
        app.cache.fill(&ticket, read.iter().map(|person| (key(person.id), person)), USUAL).await;
        people.extend(read.into_iter().map(|person| (person.id, person)));
    }
    Ok(people)
}

/// After a change of what [`Person`] shows.
pub async fn forget(app: &App, ids: &[i64]) {
    app.cache.forget(&ids.iter().map(|id| key(*id)).collect::<Vec<_>>()).await;
}

/// The people in the order of their ids. Ids that are gone are left out.
pub async fn views(app: &App, ids: &[i64]) -> Result<Vec<PersonView>> {
    let people = load(app, ids).await?;
    Ok(ids.iter().filter_map(|id| people.get(id)).map(|person| person.view(app)).collect())
}

/// The same with who follows whom, for a list with Follow buttons.
pub async fn views_with_follow(app: &App, viewer: i64, ids: &[i64]) -> Result<Vec<FollowView>> {
    let ties = sqlx::query!(
        r#"SELECT id AS "id!",
            EXISTS (SELECT 1 FROM follows WHERE follower_id = $1 AND following_id = id) AS "following!",
            EXISTS (SELECT 1 FROM follows WHERE follower_id = id AND following_id = $1) AS "follows_you!"
        FROM unnest($2::bigint[]) id"#,
        viewer,
        ids
    )
    .fetch_all(&app.read);
    let (people, ties) = tokio::try_join!(views(app, ids), async { Ok(ties.await?) })?;
    let ties: HashMap<i64, (bool, bool)> =
        ties.into_iter().map(|tie| (tie.id, (tie.following, tie.follows_you))).collect();
    Ok(people
        .into_iter()
        .map(|person| {
            let (is_following, follows_you) = ties.get(&person.user_id).copied().unwrap_or_default();
            FollowView { person, is_following, follows_you }
        })
        .collect())
}

pub fn user_not_found() -> Error {
    not_found("user_not_found", "user not found")
}
