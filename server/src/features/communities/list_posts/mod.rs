use crate::{
    app::App,
    features::posts::{
        filter::{Filter, Sort},
        list,
        view::{
            self,
            shown::{Answer, MediaItem},
        },
    },
    platform::{
        error::{Result, invalid},
        http::{Cursor, Me, Path, Query},
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Order {
    sort: Option<String>,
}

pub(super) async fn threads(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Query(order): Query<Order>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer>> {
    let sort = match order.sort.as_deref() {
        None | Some("" | "latest") => Sort::Recent,
        Some("top") => Sort::Top,
        Some("likes") => Sort::Likes,
        Some(_) => return Err(invalid("bad_request", "invalid sort; allowed: top, latest, likes")),
    };
    list::may_read_community(&app, me.id, id).await?;
    let filter = Filter { community: Some(id), sort, ..Filter::default() };
    let mut page = list::list(&app, me.id, filter, at.at(), at.limit()).await?;
    let pinned = sqlx::query_scalar!("SELECT pinned_thread_id FROM communities WHERE community_id = $1", id)
        .fetch_optional(&app.read)
        .await?
        .flatten();
    let shows_pin = view::pin_first(&app, me.id, &mut page, pinned, at.is_first()).await;
    let mut answer = view::page(&app, me.id, page).await?;
    if shows_pin && let Some(first) = answer.data.first_mut() {
        first.pinned_by_admin = Some(true);
    }
    Ok(Json(answer))
}

pub(super) async fn media(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer<MediaItem>>> {
    list::may_read_community(&app, me.id, id).await?;
    let filter = Filter { community: Some(id), has_media: true, ..Filter::default() };
    Ok(Json(view::media_page(&app, list::list(&app, me.id, filter, at.at(), at.limit()).await?)))
}
