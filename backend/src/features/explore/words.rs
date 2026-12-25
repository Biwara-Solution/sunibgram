use crate::platform::error::{Error, Result, invalid};
use serde::Deserialize;

/// SQL that is true when neither the viewer `$1` nor the person in this column blocked the other.
pub fn unblocked(person: &str) -> String {
    format!(
        "NOT EXISTS (SELECT 1 FROM user_blocks b WHERE b.blocker_id = $1 AND b.blocked_id = {person})
        AND NOT EXISTS (SELECT 1 FROM user_blocks b WHERE b.blocker_id = {person} AND b.blocked_id = $1)"
    )
}

pub(super) fn query_required() -> Error {
    invalid("query_required", "query is required")
}

/// The words without a leading @, or an error when there are none.
pub(super) fn words(text: &str) -> Result<&str> {
    match text.trim().trim_start_matches('@') {
        "" => Err(query_required()),
        words => Ok(words),
    }
}

#[derive(Deserialize)]
pub(super) struct Words {
    #[serde(default)]
    pub(super) q: String,
}
