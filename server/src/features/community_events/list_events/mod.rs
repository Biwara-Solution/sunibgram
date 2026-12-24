use crate::{
    app::App,
    features::{
        communities::community::community_not_found,
        people::paging::{NextPage, PageCursor},
    },
    platform::{
        error::Result,
        http::{Me, Path, Query},
        text,
    },
};
use axum::{Json, extract::State};
use serde::Serialize;

#[derive(Serialize)]
struct Line {
    id: i64,
    title: String,
    location: String,
    start_time: String,
    end_time: String,
}

#[derive(Serialize)]
pub(super) struct Lines {
    data: Vec<Line>,
    meta: NextPage,
}

/// What is still to come, the next one first. Then what has ended, the newest first.
pub(super) async fn list(
    State(app): State<App>,
    me: Me,
    Path(community): Path<i64>,
    Query(at): Query<PageCursor>,
) -> Result<Json<Lines>> {
    let viewer = sqlx::query!(
        r#"SELECT c.visibility = 'PUBLIC' AS "public!", m.user_id IS NOT NULL AS "member!",
            COALESCE(m.role = 'ADMIN', false) AS "admin!",
            EXISTS (SELECT 1 FROM community_bans b WHERE b.community_id = c.community_id AND b.user_id = $2)
                AS "banned!"
        FROM communities c LEFT JOIN community_members m ON m.community_id = c.community_id AND m.user_id = $2
        WHERE c.community_id = $1"#,
        community,
        me.id
    )
    .fetch_optional(&app.read)
    .await?
    .ok_or_else(community_not_found)?;
    let welcome = !viewer.banned && (viewer.public || viewer.member);
    let found = sqlx::query!(
        "SELECT e.id, e.title, e.location, e.start_time, e.end_time FROM community_events e
        WHERE e.community_id = $1 AND ($3 OR $4 AND EXISTS (SELECT 1 FROM community_event_invitees i
            WHERE i.community_event_id = e.id AND i.user_id = $2))
        ORDER BY e.end_time < now(),
            CASE WHEN e.end_time < now() THEN -extract(epoch FROM e.start_time)
                ELSE extract(epoch FROM e.start_time) END,
            e.id
        LIMIT $5 OFFSET $6",
        community,
        me.id,
        viewer.admin,
        welcome,
        at.limit(),
        at.offset()
    )
    .fetch_all(&app.read)
    .await?;
    let meta = at.next(found.len());
    let data = found.into_iter().map(|event| Line {
        id: event.id,
        title: event.title,
        location: event.location,
        start_time: text::event_time(event.start_time),
        end_time: text::event_time(event.end_time),
    });
    Ok(Json(Lines { data: data.collect(), meta }))
}
