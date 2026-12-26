use super::report::{Report, find};
use crate::{
    app::App,
    features::posts::{
        self, list,
        view::{self, shown},
    },
    platform::{error::Result, http::Path},
};
use axum::{Json, extract::State};
use serde::Serialize;
use uuid::Uuid;

#[derive(Serialize)]
pub(super) struct Details {
    #[serde(flatten)]
    report: Report,
    #[serde(skip_serializing_if = "Option::is_none")]
    post: Option<shown::Item>,
    /// More reports about the same person, open or closed.
    other_reports: i64,
    /// More open reports about the same post.
    same_post: i64,
}

pub(super) async fn one(State(app): State<App>, Path(id): Path<Uuid>) -> Result<Json<Details>> {
    let found = find(&app, id).await?;
    let others = sqlx::query!(
        r#"SELECT count(*) AS "person!",
            count(*) FILTER (WHERE status = 'pending' AND reported_post_id = $1) AS "same_post!"
        FROM reports WHERE reported_user_id = $2 AND id <> $3"#,
        found.reported_post_id,
        found.reported_user_id,
        id
    )
    .fetch_one(&app.read)
    .await?;
    // An admin sees the reported post also when it is private, so nobody is asked about here.
    let mut post = None;
    if let Some(reported) = found.reported_post_id
        && let Some(loaded) = posts::load(&app, &[reported]).await?.remove(&reported)
    {
        let row = list::Found {
            thread_id: reported,
            parent_id: loaded.parent_id,
            original_thread_id: loaded.original_id,
            at: None,
        };
        let rows = list::rows_of(&app, vec![row]).await?;
        post = view::items(&app, 0, rows).await?.pop();
    }
    Ok(Json(Details { report: found.view(&app), post, other_reports: others.person, same_post: others.same_post }))
}
