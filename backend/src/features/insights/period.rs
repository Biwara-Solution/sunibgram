use crate::{
    app::App,
    platform::error::{Result, invalid},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

const PERIODS: [i32; 3] = [7, 30, 90];

const USUAL_PERIOD: i32 = 30;

#[derive(Serialize)]
pub(super) struct Viewed {
    pub(super) id: i64,
    pub(super) content: String,
    pub(super) created_at: String,
    pub(super) views: i64,
}

#[derive(Deserialize)]
pub(super) struct Period {
    pub(super) days: Option<String>,
}

pub(super) fn period(asked: Option<&str>) -> Result<i32> {
    let days = asked.and_then(|days| days.parse().ok()).unwrap_or(USUAL_PERIOD);
    if PERIODS.contains(&days) { Ok(days) } else { Err(invalid("bad_request", "invalid number of days")) }
}

/// Views are counted from the day the database was made.
pub(super) async fn counted_since(app: &App) -> Result<DateTime<Utc>> {
    let since =
        sqlx::query_scalar!("SELECT installed_on FROM _sqlx_migrations WHERE version = 1").fetch_one(&app.read).await?;
    Ok(since)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_three_periods() {
        assert_eq!(period(None).unwrap(), 30);
        assert_eq!(period(Some("week")).unwrap(), 30);
        assert_eq!(period(Some("7")).unwrap(), 7);
        assert!(period(Some("365")).is_err());
    }
}
