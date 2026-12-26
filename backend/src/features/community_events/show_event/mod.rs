use super::{
    comment,
    event::{Author, access, author, event_not_found},
};
use crate::{
    app::App,
    features::people,
    platform::{
        error::{Result, forbidden},
        http::{Me, Path},
        text,
    },
};
use axum::{Json, extract::State};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Reaction {
    emoji: String,
    count: i64,
}

#[derive(Serialize)]
pub(super) struct Event {
    pub(super) id: i64,
    pub(super) community_id: i64,
    pub(super) created_by: Author,
    pub(super) title: String,
    pub(super) description: String,
    pub(super) location: String,
    pub(super) start_time: String,
    pub(super) end_time: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(super) banner_url: String,
    pub(super) invitees: Vec<Author>,
    pub(super) reaction_summary: Vec<Reaction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) my_reaction: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) pinned_comment: Option<comment::Comment>,
    pub(super) comment_count: i32,
    pub(super) is_admin: bool,
}

pub(super) async fn detail(app: &App, me: i64, id: i64) -> Result<Event> {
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
        r#"SELECT g.user_id AS "user_id!" FROM community_event_guests g
        JOIN users u ON u.user_id = g.user_id AND u.delete_after IS NULL
        WHERE g.community_event_id = $1 ORDER BY g.created_at, g.user_id LIMIT 200"#,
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
        Some(comment) => comment::find(app, id, comment).await?,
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

pub(super) async fn one(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Event>> {
    Ok(Json(detail(&app, me.id, id).await?))
}
