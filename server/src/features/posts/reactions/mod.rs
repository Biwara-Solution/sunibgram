use super::{
    filter::Filter,
    list::count,
    visible::{self, find_visible},
};
use crate::{
    app::App,
    features::people::{self, person::FollowView, privacy::stays},
    platform::{
        db::{cursor, start_of},
        error::{Result, forbidden},
        http::{Cursor, Me, Path, Query},
    },
};
use axum::{Json, extract::State};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::AssertSqlSafe;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub(super) struct WhichReactions {
    #[serde(default)]
    kind: String,
}

#[derive(Serialize)]
pub(super) struct Reactions {
    data: Vec<Reaction>,
    meta: ReactionsMeta,
}

#[derive(Serialize)]
struct Reaction {
    #[serde(flatten)]
    person: FollowView,
    liked: bool,
    reposted: bool,
}

#[derive(Serialize)]
struct ReactionsMeta {
    #[serde(skip_serializing_if = "Option::is_none")]
    next_cursor: Option<String>,
    /// Only on the first page.
    #[serde(skip_serializing_if = "Option::is_none")]
    quotes: Option<i64>,
}

/// Who liked or reposted a post, newest first. `?kind=likes|reposts`, or both without it.
pub(super) async fn reactions(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Query(which): Query<WhichReactions>,
    Query(at): Query<Cursor>,
) -> Result<Json<Reactions>> {
    // A private account shows only to its followers, and to the author, who got a notice about it.
    static WHO: LazyLock<String> = LazyLock::new(|| {
        // Each of the two lists is read from its index up to one page. Someone in both stands where the later
        // of the two is.
        let newest = |from: &str, not_twice: &str| {
            format!(
                "(SELECT who.user_id, who.created_at FROM {from}
                    AND (who.created_at, who.user_id) < ($4, $5) AND NOT EXISTS (SELECT 1 FROM {not_twice})
                    AND ({} OR EXISTS (SELECT 1 FROM threads t WHERE t.thread_id = $2 AND t.user_id = $1)
                        AND NOT EXISTS (SELECT 1 FROM user_blocks b
                            WHERE (b.blocker_id, b.blocked_id) IN (($1, who.user_id), (who.user_id, $1)))
                        AND {})
                ORDER BY who.created_at DESC, who.user_id DESC LIMIT $6)",
                visible::author("who"),
                stays("who.user_id")
            )
        };
        let likes = "likes l WHERE l.thread_id = $2 AND $3 <> 'reposts' AND l.user_id = ";
        let reposts =
            "threads r WHERE r.original_thread_id = $2 AND r.type = 'REPOST' AND $3 <> 'likes' AND r.user_id = ";
        format!(
            "SELECT found.user_id, EXISTS (SELECT 1 FROM {likes} found.user_id) AS liked,
                EXISTS (SELECT 1 FROM {reposts} found.user_id) AS reposted, found.created_at
            FROM ({} UNION ALL {}) found
            ORDER BY found.created_at DESC, found.user_id DESC LIMIT $6",
            newest(
                "likes who WHERE who.thread_id = $2 AND $3 <> 'reposts'",
                &format!("{reposts} who.user_id AND r.created_at > who.created_at")
            ),
            newest(
                "threads who WHERE who.original_thread_id = $2 AND who.type = 'REPOST' AND $3 <> 'likes'",
                &format!("{likes} who.user_id AND l.created_at >= who.created_at")
            ),
        )
    });
    let post = find_visible(&app, me.id, id).await?;
    if post.is_day_post() && post.user_id != me.id {
        return Err(forbidden("day_post_of_other", "forbidden"));
    }
    let (time, person) = start_of(&at)?;
    let rows: Vec<(i64, bool, bool, DateTime<Utc>)> = sqlx::query_as(AssertSqlSafe(WHO.as_str()))
        .bind(me.id)
        .bind(post.id)
        .bind(&which.kind)
        .bind(time)
        .bind(person)
        .bind(at.limit() as i64)
        .fetch_all(&app.read)
        .await?;
    let next_cursor = rows.last().filter(|_| rows.len() == at.limit()).map(|last| cursor(last.3, last.0));
    let quotes = if at.is_first() {
        Some(count(&app, me.id, &Filter { quote_of: Some(post.id), ..Filter::default() }).await?)
    } else {
        None
    };
    let ids: Vec<i64> = rows.iter().map(|row| row.0).collect();
    let data = people::views_with_follow(&app, me.id, &ids).await?.into_iter().filter_map(|person| {
        let (_, liked, reposted, _) = *rows.iter().find(|row| row.0 == person.person.user_id)?;
        Some(Reaction { person, liked, reposted })
    });
    Ok(Json(Reactions { data: data.collect(), meta: ReactionsMeta { next_cursor, quotes } }))
}
