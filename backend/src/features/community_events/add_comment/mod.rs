use super::comment::{Words, find, must_see, read_content};
use crate::{
    app::App,
    features::activity::{self, kind::Kind},
    platform::{
        error::Result,
        http::{Json as Body, Me, Path},
        text,
    },
};
use axum::{Json, extract::State, http::StatusCode};
use serde_json::{Value, json};

pub(super) async fn add(
    State(app): State<App>,
    me: Me,
    Path(event): Path<i64>,
    Body(words): Body<Words>,
) -> Result<(StatusCode, Json<Value>)> {
    let content = read_content(&words.content)?;
    let access = must_see(&app, event, me.id, "forbidden: only tagged people can comment").await?;
    let mut change = app.write.begin().await?;
    // First, for the same reason as in `posts::post::hold`.
    sqlx::query!("UPDATE community_events SET comment_count = comment_count + 1 WHERE id = $1", event)
        .execute(&mut *change)
        .await?;
    let id = sqlx::query_scalar!(
        "INSERT INTO community_event_comments (community_event_id, user_id, content) VALUES ($1, $2, $3) RETURNING id",
        event,
        me.id,
        content
    )
    .fetch_one(&mut *change)
    .await?;
    change.commit().await?;
    activity::tell_mentioned(&app, Kind::CommunityEventMention, me.id, event, content, None);
    // "@all" from an admin tells everyone who is invited.
    if access.admin && text::mentions(content).iter().any(|name| name == "all") {
        let invited = sqlx::query_scalar!(
            r#"SELECT user_id AS "user_id!" FROM community_event_guests WHERE community_event_id = $1"#,
            event
        )
        .fetch_all(&app.write)
        .await;
        // The comment is saved. An error now would make the app send it again.
        match invited {
            Ok(invited) => activity::tell(&app, Kind::CommunityEventMention, me.id, event, invited),
            Err(error) => tracing::error!("nobody is told about @all: {error}"),
        }
    }
    let saved = find(&app, event, id).await.ok().flatten();
    let answer = match saved {
        Some(comment) => serde_json::to_value(comment)?,
        None => json!({ "id": id }),
    };
    Ok((StatusCode::CREATED, Json(answer)))
}
