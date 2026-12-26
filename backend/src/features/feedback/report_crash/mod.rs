use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::{Json as Body, Me},
        limits::Limit,
    },
};
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode, header},
};
use serde::Deserialize;

const CRASHES: Limit = Limit::new("crash", 20, 60 * 60);

#[derive(Deserialize)]
pub(super) struct Crash {
    #[serde(default)]
    pub(super) message: String,
    #[serde(default)]
    pub(super) stack: String,
    #[serde(default)]
    pub(super) page: String,
}

impl Crash {
    /// The lengths are in bytes, because all of it goes to the log.
    fn fits(&self) -> bool {
        !self.message.is_empty() && self.message.len() <= 1200 && self.stack.len() <= 4000 && self.page.len() <= 300
    }
}

/// Writes a crash of the website to the log. `{:?}` keeps what was sent on one line.
pub(super) async fn crash(
    State(app): State<App>,
    me: Me,
    headers: HeaderMap,
    Body(sent): Body<Crash>,
) -> Result<StatusCode> {
    if !sent.fits() {
        return Err(invalid("bad_request", "invalid request body"));
    }
    CRASHES.allow(&app.cache, me.id).await?;
    let browser = headers.get(header::USER_AGENT).and_then(|value| value.to_str().ok()).unwrap_or_default();
    tracing::warn!(
        "BROWSER CRASH page={:?} message={:?} browser={browser:?} stack={:?}",
        sent.page,
        sent.message,
        sent.stack
    );
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crash_has_limits() {
        let crash =
            |message: &str, page: &str| Crash { message: message.into(), stack: String::new(), page: page.into() };
        assert!(crash("boom", "/").fits());
        assert!(!crash("", "/").fits() && !crash("boom", &"a".repeat(301)).fits());
    }
}
