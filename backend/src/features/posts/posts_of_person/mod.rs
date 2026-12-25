use super::{
    filter::Filter,
    list::{answer, list},
    post::{POST, REPLY, REPOST},
    view::{
        self,
        shown::{Answer, MediaItem},
    },
};
use crate::{
    app::App,
    features::people,
    platform::{
        error::Result,
        http::{Cursor, Me, Path, Query},
    },
};
use axum::{Json, extract::State};

fn by(author: i64, kind: &'static str) -> Filter {
    Filter { author: Some(author), kinds: vec![kind], ..Filter::default() }
}

pub(super) async fn by_user(
    State(app): State<App>,
    me: Me,
    Path(user): Path<i64>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer>> {
    people::may_see(&app, me.id, user).await?;
    let mut page = list(&app, me.id, by(user, POST), at.at(), at.limit()).await?;
    let pinned = sqlx::query_scalar!("SELECT pinned_thread_id FROM users WHERE user_id = $1", user)
        .fetch_optional(&app.read)
        .await?
        .flatten();
    let shows_pin = view::pin_first(&app, me.id, &mut page, pinned, at.is_first()).await;
    let mut answer = view::page(&app, me.id, page).await?;
    if shows_pin {
        answer.data[0].is_pin = true;
    }
    Ok(Json(answer))
}

pub(super) async fn replies_by_user(
    State(app): State<App>,
    me: Me,
    Path(user): Path<i64>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer>> {
    people::may_see(&app, me.id, user).await?;
    answer(&app, me.id, by(user, REPLY), &at).await
}

pub(super) async fn reposts_by_user(
    State(app): State<App>,
    me: Me,
    Path(user): Path<i64>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer>> {
    people::may_see(&app, me.id, user).await?;
    answer(&app, me.id, by(user, REPOST), &at).await
}

pub(super) async fn media_by_user(
    State(app): State<App>,
    me: Me,
    Path(user): Path<i64>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer<MediaItem>>> {
    people::may_see(&app, me.id, user).await?;
    let filter = Filter { author: Some(user), has_media: true, ..Filter::default() };
    Ok(Json(view::media_page(&app, list(&app, me.id, filter, at.at(), at.limit()).await?)))
}
