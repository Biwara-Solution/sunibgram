use crate::{
    app::App,
    features::posts::create_post,
    platform::{
        error::Result,
        http::{Form, Me, Path},
    },
};
use axum::{extract::State, response::Response};

pub(super) async fn new_post(State(app): State<App>, me: Me, Path(id): Path<i64>, form: Form) -> Result<Response> {
    create_post::create(&app, me.id, form, Some(id)).await
}
