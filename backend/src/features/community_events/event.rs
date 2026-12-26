use crate::{
    app::App,
    features::{communities::community::require_admin, people},
    platform::error::{Error, Result, forbidden, not_found},
};
use serde::Serialize;

pub(super) fn event_not_found() -> Error {
    not_found("event_not_found", "community event not found")
}

/// The same check as in the communities, with words about events.
pub(super) async fn only_admins(app: &App, community: i64, me: i64, message: &str) -> Result<()> {
    require_admin(&mut *app.write.acquire().await?, community, me).await.map_err(|error| {
        match error.is("community_admins_only") {
            true => forbidden("community_admins_only", message),
            false => error,
        }
    })
}

/// What one person is to an event.
pub(super) struct Access {
    pub(super) community_id: i64,
    pub(super) admin: bool,
    /// An admin of the community, or a guest.
    pub(super) sees: bool,
}

pub(super) async fn access(app: &App, event: i64, me: i64) -> Result<Access> {
    let found = sqlx::query!(
        r#"SELECT e.community_id,
            EXISTS (SELECT 1 FROM community_members m
                WHERE m.community_id = e.community_id AND m.user_id = $2 AND m.role = 'ADMIN') AS "admin!",
            EXISTS (SELECT 1 FROM community_event_guests g
                WHERE g.community_event_id = e.id AND g.user_id = $2) AS "guest!"
        FROM community_events e WHERE e.id = $1"#,
        event,
        me
    )
    .fetch_optional(&app.read)
    .await?
    .ok_or_else(event_not_found)?;
    Ok(Access { community_id: found.community_id, admin: found.admin, sees: found.admin || found.guest })
}

#[derive(Serialize)]
pub(super) struct Author {
    pub(super) user_id: i64,
    pub(super) username: String,
    pub(super) name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(super) avatar_url: String,
}

pub(super) fn author(app: &App, people: &std::collections::HashMap<i64, people::Person>, id: i64) -> Author {
    let view = people.get(&id).map(|person| person.view(app)).unwrap_or_default();
    Author { user_id: id, username: view.username, name: view.name, avatar_url: view.avatar_url }
}
