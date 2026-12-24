use super::{
    filter::{ENGAGEMENT, Filter, MANY_OWNERS, Owners, Sort},
    for_you::rank::Reason,
    post::{Page, Post, Row, load},
    view::{self, shown::Answer},
    visible,
};
use crate::{
    app::App,
    platform::{
        cache::MINUTE,
        db::{cursor, for_viewer, invalid_cursor, read_cursor},
        error::{Error, Result, forbidden, not_found},
        http::Cursor,
    },
};
use axum::Json;
use chrono::{DateTime, Utc};
use sqlx::{AssertSqlSafe, Postgres, QueryBuilder};
use std::{collections::HashMap, sync::LazyLock};

const TOP_MOST: usize = 500;

// shortcut: Top ranks the newest 1,000 matches. Raise it, or store a score per post, when people miss older
// popular posts.
const TOP_POOL: usize = 1000;

/// A post of a list before it is loaded.
#[derive(sqlx::FromRow)]
pub struct Found {
    pub thread_id: i64,
    pub parent_id: Option<i64>,
    pub original_thread_id: Option<i64>,
    #[sqlx(default)]
    pub at: Option<DateTime<Utc>>,
}

fn only_visible() -> String {
    format!(" AND {} AND {}", *visible::VISIBLE, *visible::PARENT_VISIBLE)
}

/// One page of posts that the viewer may see. Recent lists continue after the last post of the page before,
/// so new posts never shift or repeat rows. Top lists walk through a ranked list that all viewers share for
/// a minute.
pub async fn list(app: &App, viewer: i64, filter: Filter, at: &str, limit: usize) -> Result<Page> {
    if filter.sort == Sort::Recent {
        return recent(app, viewer, &filter, &[], at, limit).await;
    }
    let ids = top(app, viewer, &filter).await?;
    let from = if at.is_empty() { 0 } else { at.parse().map_err(|_| invalid_cursor())? };
    let (mut page, next) = page_of(app, viewer, &ids, from, limit).await?;
    page.next = (next < ids.len()).then(|| next.to_string());
    Ok(page)
}

/// A recent list without the posts in `skip`.
pub async fn recent(app: &App, viewer: i64, filter: &Filter, skip: &[i64], at: &str, limit: usize) -> Result<Page> {
    let after = if at.is_empty() { None } else { Some(read_cursor(at)?) };
    // Following and My communities read the newest posts of each owner through the index. Walking through
    // everyone's posts to find them takes five times longer, unless there are many owners.
    let owners = filter.owners();
    let many = match &owners {
        Some(owners) => {
            sqlx::query_scalar(AssertSqlSafe(format!("SELECT EXISTS ({} OFFSET {MANY_OWNERS})", owners.all)))
                .bind(viewer)
                .fetch_one(&app.read)
                .await?
        }
        None => false,
    };
    let orders = filter.orders();
    let newest = |query: &mut QueryBuilder<Postgres>, visible: bool, limit: usize| {
        query.push(format!(
            "SELECT threads.thread_id, threads.parent_id, threads.original_thread_id, {orders}.created_at AS at"
        ));
        filter.write(query);
        if let Some(Owners { all, member, owner }) = &owners {
            if many {
                // OFFSET 0 keeps the check per post, so the newest posts are read first.
                query.push(format!(" AND EXISTS ({all} AND {member} = threads.{owner} OFFSET 0)"));
            } else {
                query.push(format!(" AND threads.{owner} = owner.id"));
            }
        }
        if !skip.is_empty() {
            query.push(" AND threads.thread_id <> ALL(").push_bind(skip.to_vec()).push(")");
        }
        if let Some((time, id)) = after {
            query.push(format!(" AND ({orders}.created_at, {orders}.thread_id) < ("));
            query.push_bind(time).push(", ").push_bind(id).push(")");
        }
        if visible {
            query.push(only_visible());
        }
        query.push(format!(" ORDER BY {orders}.created_at DESC, {orders}.thread_id DESC LIMIT {limit}"));
    };
    let of_owners = |query: &mut QueryBuilder<Postgres>, visible: bool, limit: usize| {
        let all = owners.as_ref().map_or("", |owners| owners.all);
        query.push(format!("SELECT post.* FROM ({all}) AS owner (id) CROSS JOIN LATERAL ("));
        newest(query, visible, limit);
        query.push(format!(") AS post ORDER BY at DESC, thread_id DESC LIMIT {limit}"));
    };

    let each = owners.is_some() && !many;
    let mut rows: Vec<Found> = Vec::new();
    let mut complete = false;
    if each {
        // Who may see a post is the expensive part, so it is asked for the newest posts of all owners
        // together and not for a page of each. That is exact unless too many of them are hidden.
        #[derive(sqlx::FromRow)]
        struct Pooled {
            #[sqlx(flatten)]
            found: Found,
            size: i64,
        }
        let pool = 2 * (limit + 1);
        let mut query = for_viewer(viewer, "SELECT pool.* FROM (SELECT *, count(*) OVER () AS size FROM (");
        of_owners(&mut query, false, pool);
        query.push(") AS newest) AS pool JOIN threads ON threads.thread_id = pool.thread_id WHERE true");
        query.push(only_visible());
        query.push(format!(" ORDER BY pool.at DESC, pool.thread_id DESC LIMIT {}", limit + 1));
        let found: Vec<Pooled> = query.build_query_as().fetch_all(&app.read).await?;
        complete = found.len() > limit || found.first().is_some_and(|first| first.size < pool as i64);
        rows = found.into_iter().map(|row| row.found).collect();
    }
    if !complete {
        let mut query = for_viewer(viewer, "");
        // The archive holds only posts of the viewer, and the rules hide archived posts.
        let visible = !filter.archived;
        if each {
            of_owners(&mut query, visible, limit + 1);
        } else {
            newest(&mut query, visible, limit + 1);
        }
        rows = query.build_query_as().persistent(!filter.is_search()).fetch_all(&app.read).await?;
    }
    let mut next = None;
    if rows.len() > limit {
        rows.truncate(limit);
        next = rows.last().and_then(|last| Some(cursor(last.at?, last.thread_id)));
    }
    let acted = orders != "threads";
    let times: HashMap<i64, Option<DateTime<Utc>>> = rows.iter().map(|row| (row.thread_id, row.at)).collect();
    let mut rows = rows_of(app, rows).await?;
    if acted {
        for row in &mut rows {
            row.action_at = times.get(&row.post.id).copied().flatten();
        }
    }
    Ok(Page { rows, next })
}

/// Ranks the newest matches by reactions. Reposts are left out: the post behind them already carries their
/// count.
async fn top(app: &App, viewer: i64, filter: &Filter) -> Result<Vec<i64>> {
    let read = async || {
        let score = if filter.sort == Sort::Likes { "threads.like_count" } else { ENGAGEMENT };
        let mut query = for_viewer(
            viewer,
            format!("SELECT thread_id FROM (SELECT threads.thread_id, threads.created_at, {score} AS score"),
        );
        filter.write(&mut query);
        if let Some(Owners { all, owner, .. }) = filter.owners() {
            query.push(format!(" AND threads.{owner} IN ({all})"));
        }
        query.push(format!(
            " AND threads.type <> 'REPOST' ORDER BY threads.created_at DESC, threads.thread_id DESC LIMIT {TOP_POOL}
            ) AS newest ORDER BY score DESC, created_at DESC, thread_id DESC LIMIT {TOP_MOST}"
        ));
        let ids = query.build_query_scalar().persistent(!filter.is_search()).fetch_all(&app.read).await?;
        Ok::<Vec<i64>, Error>(ids)
    };
    // Replies are few and people look for their own right after sending it.
    if filter.parent.is_some() {
        return read().await;
    }
    let mine = filter.following || filter.my_communities || filter.liked || filter.saved;
    let key = format!(
        "posts:top:{}:{}",
        if mine { viewer } else { 0 },
        serde_json::to_string(filter).expect("a filter is plain data")
    );
    app.cache.shared_list(&key, MINUTE, read).await
}

/// Reads a page from an ordered list of ids, and skips posts that are gone or that the viewer may not see.
/// It also returns the place in the list where the next page starts.
pub async fn page_of(app: &App, viewer: i64, ids: &[i64], mut from: usize, limit: usize) -> Result<(Page, usize)> {
    static VISIBLE_NOW: LazyLock<String> = LazyLock::new(|| {
        format!(
            "SELECT threads.thread_id, threads.parent_id, threads.original_thread_id FROM threads
            WHERE threads.thread_id = ANY($2){}",
            only_visible()
        )
    });
    let mut picked = Vec::with_capacity(limit);
    while from < ids.len() && picked.len() < limit {
        let chunk = &ids[from..ids.len().min(from + limit)];
        let found: Vec<Found> =
            sqlx::query_as(AssertSqlSafe(VISIBLE_NOW.as_str())).bind(viewer).bind(chunk).fetch_all(&app.read).await?;
        let mut found: HashMap<i64, Found> = found.into_iter().map(|row| (row.thread_id, row)).collect();
        for id in chunk {
            if picked.len() == limit {
                break;
            }
            from += 1;
            picked.extend(found.remove(id));
        }
    }
    Ok((Page { rows: rows_of(app, picked).await?, next: None }, from))
}

/// Loads the posts, the posts they answer and the posts they repost in one step.
pub async fn rows_of(app: &App, found: Vec<Found>) -> Result<Vec<Row>> {
    let ids: Vec<i64> =
        found.iter().flat_map(|row| [Some(row.thread_id), row.parent_id, row.original_thread_id]).flatten().collect();
    let posts: HashMap<i64, Post> = load(app, &ids).await?;
    let rows = found.into_iter().filter_map(|row| {
        let post = posts.get(&row.thread_id)?.clone();
        let original = match post.original_id.filter(|_| post.is_repost()) {
            Some(original) => Some(posts.get(&original)?.clone()),
            None => None,
        };
        let parent = row.parent_id.and_then(|parent| posts.get(&parent)).cloned();
        Some(Row { post, original, parent, action_at: None, reason: None::<Reason> })
    });
    Ok(rows.collect())
}

/// How many posts of a list the viewer may see.
pub async fn count(app: &App, viewer: i64, filter: &Filter) -> Result<i64> {
    let mut query = for_viewer(viewer, "SELECT count(*)");
    filter.write(&mut query);
    query.push(only_visible());
    Ok(query.build_query_scalar().fetch_one(&app.read).await?)
}

/// Says why a list of a community is closed, so the app does not show it as empty.
pub async fn may_read_community(app: &App, viewer: i64, community: i64) -> Result<()> {
    let open = sqlx::query_scalar!(
        r#"SELECT visibility = 'PUBLIC' OR EXISTS (SELECT 1 FROM community_members m
            WHERE m.community_id = c.community_id AND m.user_id = $2) AS "open!"
        FROM communities c WHERE c.community_id = $1"#,
        community,
        viewer
    )
    .fetch_optional(&app.read)
    .await?;
    match open {
        Some(true) => Ok(()),
        Some(false) => Err(forbidden("members_only", "forbidden")),
        None => Err(not_found("community_not_found", "community not found")),
    }
}

/// Answers with one page of a list.
pub async fn answer(app: &App, viewer: i64, filter: Filter, at: &Cursor) -> Result<Json<Answer>> {
    let page = list(app, viewer, filter, at.at(), at.limit()).await?;
    Ok(Json(view::page(app, viewer, page).await?))
}
