use super::collection::own;
use crate::{
    app::App,
    features::posts::{filter::Filter, list, view::shown::Answer},
    platform::{
        error::Result,
        http::{Cursor, Me, Path, Query},
    },
};
use axum::{Json, extract::State};

pub(super) async fn posts(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer>> {
    own(&app, me.id, id).await?;
    list::answer(&app, me.id, Filter { collection: Some(id), ..Filter::default() }, &at).await
}
