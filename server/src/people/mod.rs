//! People: who they are in a list, and who may see whom.

use std::collections::HashMap;

use axum::Router;
use serde::{Deserialize, Serialize};

use crate::{
    app::App,
    core::{
        cache::{USUAL, found},
        error::{Error, Result, forbidden, not_found},
    },
};

pub mod blocks;
pub mod follows;
pub mod profile;
pub mod settings;

pub fn routes() -> Router<App> {
    Router::new().merge(blocks::routes()).merge(follows::routes()).merge(profile::routes()).merge(settings::routes())
}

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
    let copies = app.cache.get_many::<Person>(&ids.iter().map(|id| key(*id)).collect::<Vec<_>>()).await;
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
        app.cache.fill_many(read.iter().map(|person| (key(person.id), person)), USUAL).await;
        people.extend(read.into_iter().map(|person| (person.id, person)));
    }
    Ok(people)
}

/// After a change of what [`Person`] shows.
pub async fn forget(app: &App, id: i64) {
    app.cache.forget(&[key(id)]).await;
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

// Rules -----------------------------------------------------------------------------------------

pub fn user_not_found() -> Error {
    not_found("user_not_found", "user not found")
}

pub fn is_private() -> Error {
    forbidden("account_private", "this account is private")
}

pub fn is_blocked() -> Error {
    forbidden("blocked", "blocked")
}

/// What decides whether one person may see or reach another.
#[derive(Clone, Copy)]
pub struct Tie {
    pub private: bool,
    pub following: bool,
    /// One of the two blocked the other.
    pub blocked: bool,
}

/// Reads the tie from `viewer` to `user`. Someone who is leaving is not found.
pub async fn tie(app: &App, viewer: i64, user: i64) -> Result<Tie> {
    sqlx::query_as!(
        Tie,
        r#"SELECT u.is_private AS private,
            EXISTS (SELECT 1 FROM follows WHERE follower_id = $1 AND following_id = $2) AS "following!",
            EXISTS (SELECT 1 FROM user_blocks WHERE (blocker_id, blocked_id) IN (($1, $2), ($2, $1))) AS "blocked!"
        FROM users u WHERE u.user_id = $2 AND u.delete_after IS NULL"#,
        viewer,
        user
    )
    .fetch_optional(&app.read)
    .await?
    .ok_or_else(user_not_found)
}

/// Refuses when the viewer may not see what this person posts.
pub async fn may_see(app: &App, viewer: i64, user: i64) -> Result<()> {
    if viewer == user {
        return Ok(());
    }
    let tie = tie(app, viewer, user).await?;
    if tie.blocked {
        return Err(is_blocked());
    }
    if tie.private && !tie.following {
        return Err(is_private());
    }
    Ok(())
}

/// Those of `people` who blocked this person or whom this person blocked.
pub async fn blocked_among(app: &App, me: i64, people: &[i64]) -> Result<Vec<i64>> {
    Ok(sqlx::query_scalar!(
        r#"SELECT blocked_id AS "id!" FROM user_blocks WHERE blocker_id = $1 AND blocked_id = ANY($2)
        UNION SELECT blocker_id FROM user_blocks WHERE blocked_id = $1 AND blocker_id = ANY($2)"#,
        me,
        people
    )
    .fetch_all(&app.read)
    .await?)
}

/// SQL that is true while the person in this column has not asked to delete their account. Every list
/// that shows people, or something they made, needs it. Write the column with its table.
pub fn stays(person: &str) -> String {
    format!("NOT EXISTS (SELECT 1 FROM users gone WHERE gone.user_id = {person} AND gone.delete_after IS NOT NULL)")
}

/// SQL that is true when neither blocked the other, the first did not mute the second, and the second is
/// not leaving.
pub fn wants(reader: &str, other: &str) -> String {
    format!(
        "NOT EXISTS (SELECT 1 FROM user_mutes m WHERE m.user_id = {reader} AND m.muted_user_id = {other})
        AND NOT EXISTS (SELECT 1 FROM user_blocks b WHERE b.blocker_id = {reader} AND b.blocked_id = {other})
        AND NOT EXISTS (SELECT 1 FROM user_blocks b WHERE b.blocker_id = {other} AND b.blocked_id = {reader})
        AND {}",
        stays(other)
    )
}
