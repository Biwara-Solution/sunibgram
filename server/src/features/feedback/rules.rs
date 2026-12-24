use crate::platform::{
    error::{Result, invalid},
    text,
};

const BODY_MOST: usize = 5000;

pub(super) const PHOTOS_MOST: usize = 4;

pub(super) fn check_type(kind: &str) -> Result<()> {
    match kind {
        "bug" | "feature_request" => Ok(()),
        _ => Err(invalid("bad_request", "type must be bug or feature_request")),
    }
}

pub(super) fn check_status(status: &str) -> Result<()> {
    match status {
        "open" | "planned" | "in_progress" | "resolved" | "rejected" => Ok(()),
        _ => Err(invalid("bad_request", "status must be open, planned, in_progress, resolved, or rejected")),
    }
}

pub(super) fn check_body(body: &str) -> Result<&str> {
    let body = body.trim();
    if body.is_empty() {
        return Err(invalid("body_required", "body is required"));
    }
    if text::length(body) > BODY_MOST {
        return Err(invalid("body_too_long", format!("body must be {BODY_MOST} characters or less")));
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_sent_has_limits() {
        assert!(check_type("bug").is_ok() && check_type("praise").is_err());
        assert!(check_status("in_progress").is_ok() && check_status("done").is_err());
        assert_eq!(check_body(" hi ").unwrap(), "hi");
        assert!(check_body("  ").is_err() && check_body(&"a".repeat(5001)).is_err());
    }
}
