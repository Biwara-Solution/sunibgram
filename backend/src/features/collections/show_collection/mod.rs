use super::collection::{Collection, collection_not_found, own, read};
use crate::{
    app::App,
    features::posts::{filter::Filter, list, view::shown::Answer},
    platform::{
        error::Result,
        http::{Cursor, Me, Path, Query},
    },
};
use axum::{Json, extract::State};

pub(super) async fn one(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Collection>> {
    own(&app, me.id, id).await?;
    Ok(Json(read(&app, me.id, 0, Some(id)).await?.pop().ok_or_else(collection_not_found)?))
}

pub(super) async fn posts(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer>> {
    own(&app, me.id, id).await?;
    list::answer(&app, me.id, Filter { collection: Some(id), ..Filter::default() }, &at).await
}
