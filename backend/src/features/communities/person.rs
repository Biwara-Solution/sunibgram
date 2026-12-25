use crate::{
    app::App,
    features::people::{self, paging::NextPage},
};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Serialize)]
pub(super) struct Person {
    pub(super) user_id: i64,
    pub(super) username: String,
    pub(super) name: String,
    pub(super) avatar_url: String,
    pub(super) faculty: String,
}

pub(super) fn person(app: &App, people: &HashMap<i64, people::Person>, id: i64) -> Person {
    let view = people.get(&id).map(|person| person.view(app)).unwrap_or_default();
    Person {
        user_id: id,
        username: view.username,
        name: view.name,
        avatar_url: view.avatar_url,
        faculty: view.faculty_name,
    }
}

#[derive(Serialize)]
pub(super) struct Listed<T> {
    pub(super) data: Vec<T>,
    pub(super) meta: NextPage,
}
