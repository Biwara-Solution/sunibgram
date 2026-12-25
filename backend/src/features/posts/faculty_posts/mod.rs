use super::{
    filter::Filter,
    list::answer,
    post::{POST, REPOST},
    view::shown::Answer,
};
use crate::{
    app::App,
    features::people,
    platform::{
        error::{Result, forbidden, invalid},
        http::{Cursor, Me, Query},
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct OfFaculty {
    faculty_id: Option<i64>,
}

pub(super) async fn faculty(
    State(app): State<App>,
    me: Me,
    Query(asked): Query<OfFaculty>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer>> {
    let mine = people::load(&app, &[me.id]).await?.remove(&me.id).and_then(|person| person.faculty_id);
    let Some(mine) = mine else { return Err(invalid("faculty_not_found", "faculty not found")) };
    if asked.faculty_id.is_some_and(|asked| asked != mine) {
        return Err(forbidden("other_faculty", "forbidden"));
    }
    answer(&app, me.id, Filter { faculty: Some(mine), kinds: vec![POST, REPOST], ..Filter::default() }, &at).await
}
