//! GIFs of KLIPY. The server asks, so nobody sees the key and KLIPY does not see who searches for what.
//! Nothing is kept here: the API terms of KLIPY allow copies only in the app of the person who searched.

use std::{sync::LazyLock, time::Duration};

use crate::{
    app::App,
    platform::{
        error::{Error, Result, busy, invalid},
        http::Me,
        limits::Limit,
    },
};
use axum::{
    Json,
    extract::{Query, State},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Everyone shares one key.
const SEARCHES: Limit = Limit::new("gifs", 30, 60);
const LONGEST_SEARCH: usize = 100;
const LAST_PAGE: u32 = 50;

static KLIPY: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder().timeout(Duration::from_secs(10)).build().expect("a client without special settings")
});

#[derive(Deserialize)]
pub(super) struct Search {
    #[serde(default)]
    q: String,
    #[serde(default = "first")]
    page: u32,
}

fn first() -> u32 {
    1
}

#[derive(Deserialize)]
struct Found {
    result: bool,
    data: Option<Gifs>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct Gifs {
    #[serde(default)]
    data: Vec<Value>,
    #[serde(default)]
    has_next: bool,
}

/// The GIFs for some words, or the ones that are popular now.
pub(super) async fn search(State(app): State<App>, me: Me, Query(search): Query<Search>) -> Result<Json<Gifs>> {
    let words = search.q.trim();
    if words.chars().count() > LONGEST_SEARCH || !(1..=LAST_PAGE).contains(&search.page) {
        return Err(invalid("bad_request", "the search is too long, or there is no such page"));
    }
    SEARCHES.allow(&app.cache, me.id).await?;
    Ok(Json(ask(&app, words, search.page).await?))
}

async fn ask(app: &App, words: &str, page: u32) -> Result<Gifs> {
    let settings = &app.config.gifs;
    if settings.key.is_empty() {
        tracing::warn!("KLIPY_API_KEY is empty: there are no GIFs");
        return Err(busy());
    }
    let list = if words.is_empty() { "trending" } else { "search" };
    let mut query = vec![("per_page", "24".to_owned()), ("page", page.to_string())];
    if !words.is_empty() {
        query.push(("q", words.to_owned()));
    }
    let request = KLIPY.get(format!("{}/{}/gifs/{list}", settings.url, settings.key)).query(&query);
    let found: Found = async { request.send().await?.error_for_status()?.json().await }.await.map_err(failed)?;
    // KLIPY answers 200 with result false when the key is wrong or used too often.
    found.data.filter(|_| found.result).ok_or_else(|| {
        tracing::warn!("KLIPY refused: the key is wrong or used too often");
        busy()
    })
}

/// The address has the key in it, so it stays out of the log.
fn failed(error: reqwest::Error) -> Error {
    tracing::warn!("KLIPY did not answer: {}", error.without_url());
    busy()
}
