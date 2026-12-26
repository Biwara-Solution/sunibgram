use super::words::query_required;
use crate::{
    app::App,
    features::posts::{filter, list, view::shown},
    platform::{
        error::Result,
        http::{Cursor, Me, Query},
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct PostSearch {
    #[serde(default)]
    q: String,
    faculty: Option<String>,
    days: Option<String>,
    #[serde(default)]
    from: String,
}

pub(super) async fn top(
    State(app): State<App>,
    me: Me,
    Query(asked): Query<PostSearch>,
    Query(at): Query<Cursor>,
) -> Result<Json<shown::Answer>> {
    posts(&app, me.id, filter::Sort::Top, asked, &at).await
}

pub(super) async fn latest(
    State(app): State<App>,
    me: Me,
    Query(asked): Query<PostSearch>,
    Query(at): Query<Cursor>,
) -> Result<Json<shown::Answer>> {
    posts(&app, me.id, filter::Sort::Recent, asked, &at).await
}

async fn posts(app: &App, me: i64, sort: filter::Sort, asked: PostSearch, at: &Cursor) -> Result<Json<shown::Answer>> {
    let words = asked.q.trim();
    if words.is_empty() {
        return Err(query_required());
    }
    let from = asked.from.trim().trim_start_matches('@');
    let filter = filter::Filter {
        sort,
        words: words.to_owned(),
        faculty: asked.faculty.and_then(|id| id.parse().ok()).filter(|id| *id > 0),
        days: asked.days.and_then(|days| days.parse().ok()).filter(|days| *days > 0),
        username: (!from.is_empty()).then(|| from.to_owned()),
        ..filter::Filter::default()
    };
    list::answer(app, me, filter, at).await
}
