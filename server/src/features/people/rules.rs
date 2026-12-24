use crate::{
    app::App,
    platform::{
        error::{Error, Result, invalid},
        text,
    },
};
use chrono::{Months, NaiveDate, Utc};
use regex::Regex;
use std::sync::LazyLock;

pub const BIO_MOST: usize = 160;

pub fn check_name(name: &str) -> Result<()> {
    match text::length(name) {
        0 => Err(invalid("name_required", "name is required")),
        1 => Err(invalid("name_too_short", "name must be at least 2 characters")),
        2..=50 => Ok(()),
        _ => Err(invalid("name_too_long", "name must be 50 characters or less")),
    }
}

pub fn check_username(username: &str) -> Result<()> {
    static LETTERS: LazyLock<Regex> = LazyLock::new(|| Regex::new("^[a-zA-Z0-9_]+$").unwrap());
    match text::length(username) {
        0 => Err(invalid("username_required", "username is required")),
        1..=2 => Err(invalid("username_too_short", "username must be at least 3 characters")),
        31.. => Err(invalid("username_too_long", "username must be 30 characters or less")),
        _ if !LETTERS.is_match(username) => {
            Err(invalid("username_letters", "username may only contain letters, numbers, and underscores"))
        }
        _ => Ok(()),
    }
}

pub fn check_bio(bio: &str) -> Result<()> {
    if text::length(bio) > BIO_MOST {
        return Err(invalid("bio_too_long", format!("bio must be {BIO_MOST} characters or less")));
    }
    Ok(())
}

pub fn check_birthday(day: NaiveDate) -> Result<()> {
    let today = Utc::now().with_timezone(&text::WIB).date_naive();
    if day > today {
        return Err(invalid("birthday_future", "birthday_date cannot be in the future"));
    }
    if day < NaiveDate::from_ymd_opt(1900, 1, 1).expect("a day") {
        return Err(invalid("birthday_too_old", "birthday_date is too long ago"));
    }
    if day > today - Months::new(17 * 12) {
        return Err(invalid("too_young", "you must be at least 17 years old"));
    }
    Ok(())
}

pub fn username_taken() -> Error {
    invalid("username_taken", "username already taken")
}

pub async fn check_faculty(app: &App, id: i64) -> Result<()> {
    let there = sqlx::query_scalar!(r#"SELECT EXISTS (SELECT 1 FROM faculties WHERE faculty_id = $1) AS "there!""#, id)
        .fetch_one(&app.read)
        .await?;
    if there { Ok(()) } else { Err(invalid("faculty_not_found", "faculty not found")) }
}

/// A campus that someone can study at. "All regions" is only for events.
pub async fn check_campus(app: &App, id: i64) -> Result<()> {
    let there = sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM faculty_locations WHERE id = $1 AND NOT is_all_regions) AS "there!""#,
        id
    )
    .fetch_one(&app.read)
    .await?;
    if there { Ok(()) } else { Err(invalid("campus_not_found", "faculty location not found")) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeDelta;

    #[test]
    fn names_and_birthdays_follow_the_rules() {
        assert!(check_name("Al").is_ok() && check_name("A").is_err() && check_name(&"a".repeat(51)).is_err());
        for (name, ok) in [("abc", true), ("ab", false), ("a_b9", true), ("a b c", false), ("a.bc", false)] {
            assert_eq!(check_username(name).is_ok(), ok, "{name}");
        }
        assert!(check_username(&"a".repeat(31)).is_err());
        let today = Utc::now().with_timezone(&text::WIB).date_naive();
        assert!(check_birthday(today + TimeDelta::days(1)).unwrap_err().is("birthday_future"));
        assert!(check_birthday(today - Months::new(16 * 12)).unwrap_err().is("too_young"));
        assert!(check_birthday(today - Months::new(17 * 12)).is_ok());
        assert!(check_birthday(NaiveDate::from_ymd_opt(1899, 12, 31).unwrap()).unwrap_err().is("birthday_too_old"));
    }
}
