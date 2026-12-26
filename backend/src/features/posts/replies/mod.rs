use super::{
    filter::{Filter, Sort},
    list::{Found, list, rows_of},
    post::Row,
    view::{self, shown::Answer},
    visible,
};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Cursor, Me, Path, Query},
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;
use sqlx::AssertSqlSafe;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub(super) struct ChainSort {
    #[serde(default)]
    sort: String,
}

/// An open post. The first page holds the posts it answers, the post, what its author added below it, and
/// the first replies by others. Later pages hold more replies.
pub(super) async fn chain(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Query(asked): Query<ChainSort>,
    Query(at): Query<Cursor>,
) -> Result<Json<Answer>> {
    let post = match visible::find_visible(&app, me.id, id).await {
        Err(error) if error.is("post_not_found") => return Err(visible::why_hidden(&app, me.id, id).await?),
        post => post?,
    };
    let sort = if asked.sort == "recent" { Sort::Recent } else { Sort::Top };
    let filter = Filter { parent: Some(post.id), not_author: Some(post.user_id), sort, ..Filter::default() };
    let mut page = list(&app, me.id, filter, at.at(), at.limit()).await?;
    if at.is_first() {
        let mut rows = around(&app, me.id, post.id).await?;
        rows.append(&mut page.rows);
        page.rows = rows;
    }
    Ok(Json(view::page(&app, me.id, page).await?))
}

/// What surrounds an open post, in reading order: the posts it answers, the post, and the posts its author
/// added below it.
async fn around(app: &App, viewer: i64, id: i64) -> Result<Vec<Row>> {
    static AROUND: LazyLock<String> = LazyLock::new(|| {
        format!(
            "WITH RECURSIVE above AS (
                SELECT thread_id, parent_id, 0 AS depth FROM threads WHERE thread_id = $2
                UNION ALL
                SELECT t.thread_id, t.parent_id, above.depth + 1
                FROM threads t JOIN above ON t.thread_id = above.parent_id WHERE above.depth < 100
            ), below AS (
                SELECT thread_id, user_id, 0 AS depth, created_at FROM threads WHERE thread_id = $2
                UNION ALL
                SELECT t.thread_id, t.user_id, below.depth + 1, t.created_at
                FROM threads t JOIN below ON t.parent_id = below.thread_id AND t.user_id = below.user_id
                WHERE below.depth < 100
            )
            SELECT threads.thread_id, threads.parent_id, threads.original_thread_id FROM (
                SELECT thread_id, -depth AS place, NULL::timestamptz AS made FROM above
                UNION ALL
                (SELECT thread_id, depth, created_at FROM below WHERE depth > 0 ORDER BY depth, created_at LIMIT 100)
            ) around JOIN threads ON threads.thread_id = around.thread_id
            WHERE {} ORDER BY place, made",
            *visible::VISIBLE
        )
    });
    let mut found: Vec<Found> =
        sqlx::query_as(AssertSqlSafe(AROUND.as_str())).bind(viewer).bind(id).fetch_all(&app.read).await?;
    // A reply stays readable when the post it answers is gone.
    let ids: Vec<i64> = found.iter().map(|row| row.thread_id).collect();
    for row in &mut found {
        row.parent_id = row.parent_id.filter(|parent| ids.contains(parent));
    }
    rows_of(app, found).await
}
