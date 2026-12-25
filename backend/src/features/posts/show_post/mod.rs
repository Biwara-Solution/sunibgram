use super::view::{self, shown::Item};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Path},
    },
};
use axum::{Json, extract::State};

pub(super) async fn one(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Item>> {
    Ok(Json(view::one(&app, me.id, id).await?))
}
