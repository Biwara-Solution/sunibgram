use super::{filter::Filter, list::answer, view::shown::Answer};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Cursor, Me, Query},
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Words {
    #[serde(default)]
    q: String,
}

pub(super) async fn read(
    State(app): State<App>,
    me: Me,
    Query(words): Query<Words>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer>> {
    let filter = Filter { archived: true, words: words.q.trim().to_owned(), ..Filter::default() };
    answer(&app, me.id, filter, &at).await
}
