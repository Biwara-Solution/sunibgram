//! Every error of the API is `{"code": "...", "message": "..."}`. The website picks its words by the
//! code, so a code never changes. What broke inside goes to the log and never to the client.

use super::db;
use axum::{
    Json,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::{Map, Value, json};
use std::borrow::Cow;

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug)]
pub struct Error {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
    retry_after: Option<u64>,
    /// More fields for the answer, such as whether a post is hidden or deleted.
    more: Map<String, Value>,
}

impl Error {
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self { status, code, message: message.into(), retry_after: None, more: Map::new() }
    }

    pub fn with(mut self, name: &str, value: impl Into<Value>) -> Self {
        self.more.insert(name.to_owned(), value.into());
        self
    }

    pub fn retry_after(mut self, seconds: u64) -> Self {
        self.retry_after = Some(seconds);
        self
    }

    pub fn is(&self, code: &str) -> bool {
        self.code == code
    }
}

/// 400: the request is wrong, or no longer possible.
pub fn invalid(code: &'static str, message: impl Into<String>) -> Error {
    Error::new(StatusCode::BAD_REQUEST, code, message)
}

/// 403: this person may not do it.
pub fn forbidden(code: &'static str, message: impl Into<String>) -> Error {
    Error::new(StatusCode::FORBIDDEN, code, message)
}

/// 404: it does not exist, or this person may not know that it does.
pub fn not_found(code: &'static str, message: impl Into<String>) -> Error {
    Error::new(StatusCode::NOT_FOUND, code, message)
}

/// 500, with the reason in the log only.
pub fn internal(reason: impl std::fmt::Display) -> Error {
    tracing::error!("internal error: {reason}");
    Error::new(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal error")
}

/// 503: too much work at this moment. The app waits and asks again by itself.
pub fn busy() -> Error {
    Error::new(StatusCode::SERVICE_UNAVAILABLE, "try_again", "try again in a moment").retry_after(1)
}

/// The number that Postgres gives an error. Empty for other errors.
fn code(error: &sqlx::Error) -> Cow<'_, str> {
    error.as_database_error().and_then(|error| error.code()).unwrap_or_default()
}

impl From<sqlx::Error> for Error {
    fn from(error: sqlx::Error) -> Self {
        match error {
            sqlx::Error::PoolTimedOut => {
                tracing::warn!("no free database connection");
                busy()
            }
            // Postgres restarts, or the network lost the connection. 57P01: an admin ended it.
            error if matches!(&error, sqlx::Error::Io(_) | sqlx::Error::PoolClosed) || code(&error) == "57P01" => {
                tracing::warn!("lost a database connection: {error}");
                db::connection_broke();
                busy()
            }
            // Postgres cannot store U+0000, in text (22021) or in JSON (22P05). No keyboard writes it.
            error if matches!(&*code(&error), "22021" | "22P05") => {
                invalid("bad_request", "the text has a character that cannot be saved")
            }
            error => internal(error),
        }
    }
}

impl From<redis::RedisError> for Error {
    fn from(error: redis::RedisError) -> Self {
        internal(error)
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        internal(error)
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let mut body = json!({ "code": self.code, "message": self.message });
        body.as_object_mut().expect("an object").extend(self.more);
        let mut answer = (self.status, Json(body)).into_response();
        if let Some(seconds) = self.retry_after {
            answer.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from(seconds));
        }
        answer
    }
}

/// The unique index or check that refused a change.
pub fn refused_by(error: &sqlx::Error) -> Option<&str> {
    error.as_database_error().and_then(|error| error.constraint())
}
