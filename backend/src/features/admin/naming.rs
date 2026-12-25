use crate::{
    app::App,
    platform::{
        error::{Error, Result, invalid},
        text,
    },
};
use axum::Json;
use serde::Deserialize;
use serde_json::{Value, json};

/// A name without the spaces around it. `what` and `field` are the words of the refusal.
pub(super) fn name_of<'a>(sent: &'a str, what: &str, field: &str, most: usize) -> Result<&'a str> {
    let name = sent.trim();
    if name.is_empty() {
        return Err(invalid("name_required", format!("{what} name is required")));
    }
    if text::length(name) > most {
        return Err(invalid("name_too_long", format!("{field} must be {most} characters or less")));
    }
    Ok(name)
}

/// The two refusals an admin can cause: the name is taken, or something still points at the row.
pub(super) fn refused(error: sqlx::Error) -> Error {
    match error.as_database_error().and_then(|error| error.code()).as_deref() {
        Some("23505") => invalid("name_taken", "name is already used"),
        Some("23503" | "23001") => invalid("still_in_use", "still in use"),
        _ => error.into(),
    }
}

/// Answers a change of one row, and drops the copy of its list.
pub(super) async fn changed(
    app: &App,
    result: Result<sqlx::postgres::PgQueryResult, sqlx::Error>,
    missing: Error,
    copy: &str,
    message: &str,
) -> Result<Json<Value>> {
    if result.map_err(refused)?.rows_affected() == 0 {
        return Err(missing);
    }
    app.cache.forget(&[copy]).await;
    Ok(Json(json!({ "message": message })))
}

#[derive(Deserialize)]
pub(super) struct Named {
    #[serde(default)]
    pub(super) name: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_trimmed_and_limited() {
        assert_eq!(name_of("  Arts ", "category", "name", 100).unwrap(), "Arts");
        assert_eq!(name_of("  ", "role", "name", 50).unwrap_err().message, "role name is required");
        assert!(name_of(&"é".repeat(50), "role", "name", 50).is_ok());
        assert!(name_of(&"a".repeat(51), "role", "name", 50).unwrap_err().is("name_too_long"));
    }
}
