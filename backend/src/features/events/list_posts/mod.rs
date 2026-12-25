use super::event::find;
use crate::{
    app::App,
    features::posts::{
        filter, list,
        post::POST,
        view::{self, shown},
    },
    platform::{
        error::{Result, invalid},
        http::{Cursor, Me, Path, Query},
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
pub(super) struct PostSort {
    #[serde(default)]
    sort: String,
}

/// The posts of an event. The one that the organiser pinned is on top.
pub(super) async fn posts(
    State(app): State<App>,
    me: Me,
    Path(id): Path<Uuid>,
    Query(asked): Query<PostSort>,
    Query(at): Query<Cursor>,
) -> Result<Json<shown::Answer>> {
    find(&app.read, me.id, false, id).await?;
    let sort = match asked.sort.as_str() {
        "" | "latest" => filter::Sort::Recent,
        "top" => filter::Sort::Top,
        _ => return Err(invalid("invalid_sort", "invalid sort: use latest or top")),
    };
    let filter = filter::Filter { event: Some(id), kinds: vec![POST], sort, ..filter::Filter::default() };
    let mut page = list::list(&app, me.id, filter, at.at(), at.limit()).await?;
    let pinned = sqlx::query_scalar!("SELECT pinned_thread_id FROM events WHERE id = $1", id)
        .fetch_optional(&app.read)
        .await?
        .flatten();
    let shows_pin = view::pin_first(&app, me.id, &mut page, pinned, at.is_first()).await;
    let mut answer = view::page(&app, me.id, page).await?;
    if shows_pin {
        answer.data[0].pinned_by_event_admin = Some(true);
    }
    Ok(Json(answer))
}
