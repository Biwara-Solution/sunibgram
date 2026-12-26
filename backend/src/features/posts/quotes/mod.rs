use super::{filter::Filter, list::answer, view::shown::Answer, visible};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Cursor, Me, Path, Query},
    },
};
use axum::{Json, extract::State};

pub(super) async fn quotes(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer>> {
    let post = visible::find_visible(&app, me.id, id).await?;
    answer(&app, me.id, Filter { quote_of: Some(post.id), ..Filter::default() }, &at).await
}
