mod candidates;
pub mod rank;

use super::{
    filter::Filter,
    for_you::{
        candidates::{gather, history},
        rank::{Ranked, Reason, rank},
    },
    list::{page_of, recent},
    post::{POST, Page},
    view::{self, shown::Answer},
};
use crate::{
    app::App,
    platform::{
        db::invalid_cursor,
        error::{Result, internal},
        http::{Cursor, Me, Query},
    },
};
use axum::{Json, extract::State};
use chrono::Utc;
use rand::RngExt;
use std::{collections::HashMap, time::Duration};
use tokio::{sync::Semaphore, time::timeout};

const VISIT_LASTS: Duration = Duration::from_secs(30 * 60);

/// Ranking is the heaviest thing the database does. When a thousand people open the app at once, the ones
/// who would wait longer than [`LONGEST_WAIT`] see the newest posts first for that visit.
static RANKING: Semaphore = Semaphore::const_new(8);

const LONGEST_WAIT: Duration = Duration::from_secs(1);

async fn rank_now(app: &App, viewer: i64) -> Result<Vec<Ranked>> {
    let _turn = timeout(LONGEST_WAIT, RANKING.acquire()).await.map_err(|_| internal("too many at once"))?;
    let now = Utc::now();
    let pool = gather(app, viewer, now).await?;
    // Without history the feed is less personal, but still a feed.
    let history = history(app, viewer, now).await.unwrap_or_default();
    Ok(rank(viewer, pool, &history, now))
}

/// The ranked posts of a visit. When they are gone (Redis down, or a tab left open for long) it ranks again:
/// the app already skips posts it has on screen. When ranking fails or too many others are waiting, the list
/// is empty and the whole visit is newest first.
async fn visit_of(app: &App, viewer: i64, visit: &str) -> Vec<Ranked> {
    let key = format!("feed:foryou:{viewer}:{visit}");
    if let Some(ranked) = app.cache.get(&key).await {
        return ranked;
    }
    let ranked = rank_now(app, viewer).await.unwrap_or_else(|_| {
        tracing::warn!("for you: posts not ranked");
        Vec::new()
    });
    let _ = app.cache.set(&key, &ranked, VISIT_LASTS).await;
    ranked
}

/// One page of the feed. The first page ranks a new list and keeps it for the visit, so the order stays the
/// same while the student scrolls. After the last ranked post the feed goes on with everything else, newest
/// first, and ends with the posts this student has already seen three times. Without those, someone who
/// reads everything would get an empty feed.
///
/// Cursors: "r.<visit>.<place>" inside the ranked list, "o.<visit>.<recent cursor>" in the older posts and
/// "s.<visit>.<recent cursor>" in the seen ones.
pub async fn for_you(app: &App, viewer: i64, at: &str, limit: usize) -> Result<Page> {
    let (mut part, visit, mut place) = if at.is_empty() {
        ("r", hex::encode(rand::rng().random::<[u8; 6]>()), "0".to_owned())
    } else {
        let mut parts = at.splitn(3, '.');
        match (parts.next(), parts.next(), parts.next()) {
            (Some(part @ ("r" | "o" | "s")), Some(visit), Some(place))
                if visit.len() == 12 && visit.bytes().all(|byte| byte.is_ascii_hexdigit()) =>
            {
                (part, visit.to_owned(), place.to_owned())
            }
            _ => return Err(invalid_cursor()),
        }
    };
    let ranked = visit_of(app, viewer, &visit).await;
    let ids: Vec<i64> = ranked.iter().map(|post| post.id).collect();
    let mut page = Page::default();
    if part == "r" {
        let from = place.parse().map_err(|_| invalid_cursor())?;
        let next;
        (page, next) = page_of(app, viewer, &ids, from, limit).await?;
        let mut reasons: HashMap<i64, Reason> = ranked.into_iter().map(|post| (post.id, post.reason)).collect();
        for row in &mut page.rows {
            row.reason = reasons.remove(&row.post.id);
        }
        if next < ids.len() {
            page.next = Some(format!("r.{visit}.{next}"));
            return Ok(page);
        }
        if page.rows.len() == limit {
            page.next = Some(format!("o.{visit}."));
            return Ok(page);
        }
        (part, place) = ("o", String::new());
    }
    loop {
        let filter = Filter { kinds: vec![POST], wanted: part == "o", seen_often: part == "s", ..Filter::default() };
        let mut rest = recent(app, viewer, &filter, &ids, &place, limit - page.rows.len()).await?;
        page.rows.append(&mut rest.rows);
        if let Some(next) = rest.next {
            page.next = Some(format!("{part}.{visit}.{next}"));
            return Ok(page);
        }
        if part == "s" {
            return Ok(page);
        }
        (part, place) = ("s", String::new());
        if page.rows.len() == limit {
            page.next = Some(format!("s.{visit}."));
            return Ok(page);
        }
    }
}

pub async fn read(State(app): State<App>, me: Me, Query(at): Query<Cursor>) -> Result<Json<Answer>> {
    // Read before the feed, so a post that arrives in between is counted as new.
    let last_id = if at.is_first() {
        sqlx::query_scalar!("SELECT max(thread_id) FROM threads").fetch_one(&app.read).await?
    } else {
        None
    };
    let page = for_you(&app, me.id, at.at(), at.limit()).await?;
    let mut answer = view::page(&app, me.id, page).await?;
    answer.meta.last_id = last_id;
    Ok(Json(answer))
}
