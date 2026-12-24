use super::{filter::Filter, list::answer, view::shown::Answer};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Cursor, Me, Query},
    },
};
use axum::{Json, extract::State};

pub(super) async fn following(State(app): State<App>, me: Me, Query(at): Query<Cursor>) -> Result<Json<Answer>> {
    answer(&app, me.id, Filter { following: true, ..Filter::default() }, &at).await
}

pub(super) async fn liked(State(app): State<App>, me: Me, Query(at): Query<Cursor>) -> Result<Json<Answer>> {
    answer(&app, me.id, Filter { liked: true, ..Filter::default() }, &at).await
}

pub(super) async fn saved(State(app): State<App>, me: Me, Query(at): Query<Cursor>) -> Result<Json<Answer>> {
    answer(&app, me.id, Filter { saved: true, ..Filter::default() }, &at).await
}
