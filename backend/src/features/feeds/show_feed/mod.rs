use super::feed::{Feed, find, people_of};
use crate::{
    app::App,
    features::{
        people::{self, person::PersonView},
        posts::{
            filter::Filter,
            list,
            post::POST,
            view::{self, shown::Answer},
        },
    },
    platform::{
        error::Result,
        http::{Cursor, Me, Path, Query},
    },
};
use axum::{Json, extract::State};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Opened {
    #[serde(flatten)]
    feed: Feed,
    people_count: usize,
    /// Only the owner gets the names.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    people: Vec<PersonView>,
}

pub(super) async fn one(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Opened>> {
    let feed = find(&app, me.id, id).await?;
    let ids = people_of(&app, id).await?;
    let people = if feed.owner_id == me.id { people::views(&app, &ids).await? } else { Vec::new() };
    Ok(Json(Opened { feed, people_count: ids.len(), people }))
}

pub(super) async fn posts(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer>> {
    let feed = find(&app, me.id, id).await?;
    let people = people_of(&app, id).await?;
    // Without a topic and a person the filter would let every post through.
    if feed.topics.is_empty() && people.is_empty() {
        return Ok(Json(view::page(&app, me.id, Default::default()).await?));
    }
    let filter = Filter { topics: feed.topics, or_by: people, kinds: vec![POST], ..Filter::default() };
    list::answer(&app, me.id, filter, &at).await
}
