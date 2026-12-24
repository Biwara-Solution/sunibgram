//! How often something may happen. The counters are in Redis, so they hold for all servers together.

use std::{fmt::Display, time::Duration};

use axum::http::StatusCode;

use super::{
    cache::Cache,
    error::{Error, Result},
};

#[derive(Clone, Copy)]
pub struct Limit {
    pub name: &'static str,
    pub most: i64,
    pub window: Duration,
}

impl Limit {
    pub const fn new(name: &'static str, most: i64, seconds: u64) -> Self {
        Self { name, most, window: Duration::from_secs(seconds) }
    }

    fn key(&self, who: impl Display) -> String {
        format!("ratelimit:{}:{who}", self.name)
    }

    /// Counts one, and refuses above the limit. Without Redis nothing is refused: a short time without
    /// limits is better than nobody getting in.
    pub async fn allow(&self, cache: &Cache, who: impl Display) -> Result<()> {
        self.allow_many(cache, who, 1).await
    }

    pub async fn allow_many(&self, cache: &Cache, who: impl Display, many: i64) -> Result<()> {
        match cache.count(&self.key(who), many, self.window).await {
            Ok((count, left)) if count > self.most => Err(too_many(left)),
            _ => Ok(()),
        }
    }

    /// Refuses at the limit without counting. Use it with [`Limit::failed`].
    pub async fn check(&self, cache: &Cache, who: impl Display) -> Result<()> {
        match cache.counted(&self.key(who)).await {
            Ok((count, left)) if count >= self.most => Err(too_many(left)),
            _ => Ok(()),
        }
    }

    pub async fn failed(&self, cache: &Cache, who: impl Display) {
        let _ = cache.count(&self.key(who), 1, self.window).await;
    }
}

fn too_many(left: Duration) -> Error {
    let seconds = left.as_secs_f64().round().max(1.0) as u64;
    let text = match (seconds / 60, seconds % 60) {
        (0, seconds) => format!("{seconds} seconds"),
        (minutes, 0) => format!("{minutes} minutes"),
        (minutes, seconds) => format!("{minutes} minutes {seconds} seconds"),
    };
    Error::new(StatusCode::TOO_MANY_REQUESTS, "too_many", format!("try again in {text}")).retry_after(seconds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wait_is_in_words() {
        assert_eq!(too_many(Duration::from_secs(90)).message, "try again in 1 minutes 30 seconds");
        assert_eq!(too_many(Duration::from_secs(120)).message, "try again in 2 minutes");
        assert_eq!(too_many(Duration::from_millis(100)).message, "try again in 1 seconds");
    }
}
