//! Times and words as the website expects them.

use std::{collections::BTreeSet, sync::LazyLock};

use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, TimeZone, Utc};
use regex::Regex;

use super::error::{Result, invalid};

/// Jakarta. Every campus reads this time.
pub const WIB: FixedOffset = FixedOffset::east_opt(7 * 60 * 60).unwrap();

/// "2026-12-24 15:04" in Jakarta.
pub fn time(at: DateTime<Utc>) -> String {
    at.with_timezone(&WIB).format("%Y-%m-%d %H:%M").to_string()
}

/// Campus events also show seconds, because the app reads this format for them.
pub fn event_time(at: DateTime<Utc>) -> String {
    at.with_timezone(&WIB).format("%Y-%m-%d %H:%M:%S").to_string()
}

pub fn day_in_words(at: DateTime<Utc>) -> String {
    at.with_timezone(&WIB).format("%-d %B %Y").to_string()
}

/// Reads what [`time`] writes, or a time with its own zone.
pub fn read_time(text: &str) -> Option<DateTime<Utc>> {
    if let Ok(at) = DateTime::parse_from_rfc3339(text) {
        return Some(at.to_utc());
    }
    let at = NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M").ok()?;
    Some(WIB.from_local_datetime(&at).single()?.to_utc())
}

/// The same, or what a date field in the browser or [`event_time`] writes.
pub fn read_event_time(text: &str) -> Option<DateTime<Utc>> {
    let text = text.trim();
    read_time(text).or_else(|| {
        let at = ["%Y-%m-%d %H:%M:%S", "%Y-%m-%dT%H:%M"]
            .iter()
            .find_map(|layout| NaiveDateTime::parse_from_str(text, layout).ok())?;
        Some(WIB.from_local_datetime(&at).single()?.to_utc())
    })
}

/// "2026-12-24".
pub fn read_date(text: &str, field: &str) -> Result<NaiveDate> {
    match text.trim() {
        "" => Err(invalid("bad_request", format!("{field} is required"))),
        text => NaiveDate::parse_from_str(text, "%Y-%m-%d")
            .map_err(|_| invalid("bad_request", format!("{field} must use YYYY-MM-DD format"))),
    }
}

pub fn time_ago(at: DateTime<Utc>) -> String {
    let seconds = (Utc::now() - at).num_seconds().max(1);
    let (amount, unit) = match seconds {
        ..60 => (seconds, "second"),
        60..3_600 => (seconds / 60, "minute"),
        3_600..86_400 => (seconds / 3_600, "hour"),
        86_400..604_800 => (seconds / 86_400, "day"),
        604_800..2_592_000 => (seconds / 604_800, "week"),
        2_592_000..31_536_000 => (seconds / 2_592_000, "month"),
        _ => (seconds / 31_536_000, "year"),
    };
    format!("{amount} {unit}{} ago", if amount == 1 { "" } else { "s" })
}

/// How long a text is for a reader: letters, not bytes.
pub fn length(text: &str) -> usize {
    text.chars().count()
}

/// The hashtags of a text, small, each once, in order of the alphabet.
pub fn hashtags(text: &str) -> Vec<String> {
    static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new("#([a-zA-Z0-9_]+)").unwrap());
    let tags: BTreeSet<String> =
        TAG.captures_iter(text).map(|tag| tag[1].to_lowercase()).filter(|tag| tag.len() <= 100).collect();
    tags.into_iter().collect()
}

/// The usernames after an @, small, each once. The app also writes them as "@[name|id]".
pub fn mentions(text: &str) -> Vec<String> {
    static MENTION: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"@\[([a-zA-Z0-9_.]+)\|\d+\]|@([a-zA-Z0-9_.]+)").unwrap());
    let names: BTreeSet<String> = MENTION
        .captures_iter(text)
        .filter_map(|name| name.get(1).or(name.get(2)))
        .map(|name| name.as_str().trim_end_matches('.').to_lowercase())
        .filter(|name| !name.is_empty())
        .collect();
    names.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;

    #[test]
    fn times_are_those_of_jakarta() {
        let at = Utc.with_ymd_and_hms(2026, 12, 24, 18, 5, 0).unwrap();
        assert_eq!(time(at), "2026-12-25 01:05");
        assert_eq!(day_in_words(at), "25 December 2026");
        assert_eq!(read_time("2026-12-25 01:05"), Some(at));
        assert_eq!(read_time("2026-12-24T18:05:00Z"), Some(at));
        assert_eq!(read_time("tomorrow"), None);
    }

    #[test]
    fn ages_are_in_words() {
        for (seconds, want) in [
            (0, "1 second ago"),
            (59, "59 seconds ago"),
            (60, "1 minute ago"),
            (7_300, "2 hours ago"),
            (86_400, "1 day ago"),
            (1_209_600, "2 weeks ago"),
            (5_184_000, "2 months ago"),
            (63_072_000, "2 years ago"),
        ] {
            assert_eq!(time_ago(Utc::now() - TimeDelta::seconds(seconds)), want);
        }
    }

    #[test]
    fn tags_and_names_are_found_once() {
        assert_eq!(hashtags("#Binus and #binus, #UAS_2026"), ["binus", "uas_2026"]);
        assert_eq!(mentions("hi @Sari. and @[devin.hi|12] @sari"), ["devin.hi", "sari"]);
        assert!(hashtags("no # tag").is_empty());
    }
}
