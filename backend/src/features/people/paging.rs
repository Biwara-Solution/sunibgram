use crate::platform::db;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// For short lists. Their cursor is the number of the next page, and a page that is
/// not full is the last one.
#[derive(Deserialize)]
pub struct PageCursor {
    cursor: Option<String>,
    limit: Option<i64>,
}

impl PageCursor {
    pub fn page(&self) -> i64 {
        self.cursor.as_deref().and_then(|page| page.parse().ok()).unwrap_or(1).clamp(1, 10_000)
    }

    pub fn limit(&self) -> i64 {
        self.limit.unwrap_or(20).clamp(1, 100)
    }

    pub fn offset(&self) -> i64 {
        (self.page() - 1) * self.limit()
    }

    pub fn next(&self, got: usize) -> NextPage {
        NextPage { next_cursor: (got as i64 >= self.limit()).then(|| (self.page() + 1).to_string()) }
    }
}

#[derive(Serialize)]
pub struct NextPage {
    #[serde(skip_serializing_if = "Option::is_none")]
    next_cursor: Option<String>,
}

impl NextPage {
    /// For a list that is newest first and gets new rows all the time. Its cursor is the last row of the
    /// page, so nothing comes twice and nothing is left out when others arrive in between.
    pub fn after<T>(rows: &[T], limit: usize, place: impl Fn(&T) -> (DateTime<Utc>, i64)) -> Self {
        let last = rows.last().filter(|_| rows.len() >= limit).map(place);
        Self { next_cursor: last.map(|(at, id)| db::cursor(at, id)) }
    }
}
