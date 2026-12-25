use super::comment::{Comment, Found, must_see, views};
use crate::{
    app::App,
    features::people::paging::NextPage,
    platform::{
        db::start_of,
        error::Result,
        http::{Cursor, Me, Path, Query},
    },
};
use axum::{Json, extract::State};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Comments {
    data: Vec<Comment>,
    meta: NextPage,
}

/// Newest first.
pub(super) async fn list(
    State(app): State<App>,
    me: Me,
    Path(event): Path<i64>,
    Query(at): Query<Cursor>,
) -> Result<Json<Comments>> {
    must_see(&app, event, me.id, "forbidden: you cannot view this event").await?;
    let (before, id) = start_of(&at)?;
    let found = sqlx::query_as!(
        Found,
        "SELECT m.id, m.user_id, m.content, m.created_at FROM community_event_comments m
        JOIN users u ON u.user_id = m.user_id AND u.delete_after IS NULL
        WHERE m.community_event_id = $1 AND m.created_at <= $2 AND (m.created_at, m.id) < ($2, $3)
        ORDER BY m.created_at DESC, m.id DESC LIMIT $4",
        event,
        before,
        id,
        at.limit() as i64
    )
    .fetch_all(&app.read)
    .await?;
    let meta = NextPage::after(&found, at.limit(), |row| (row.created_at, row.id));
    Ok(Json(Comments { data: views(&app, found).await?, meta }))
}
