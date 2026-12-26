use crate::platform::{
    error::{Error, Result, invalid},
    text,
};

/// The emails of the universities that can join. The website has the same list, in auth/universities.ts.
const ENDINGS: [&str; 1] = ["@binus.ac.id"];

pub fn clean_email(email: &str) -> String {
    email.trim().to_lowercase()
}

pub fn check_email(email: &str) -> Result<()> {
    if email.is_empty() {
        return Err(invalid("email_required", "email is required"));
    }
    match ENDINGS.iter().find_map(|ending| email.strip_suffix(ending)) {
        Some(name) if !name.is_empty() && !name.contains(|c: char| c == '@' || c.is_whitespace()) => Ok(()),
        _ => Err(invalid("email_domain", format!("email must end in {}", ENDINGS.join(" or ")))),
    }
}

pub fn check_password(password: &str) -> Result<()> {
    if text::length(password) < 10 {
        return Err(invalid("password_too_short", "password must be at least 10 characters"));
    }
    // bcrypt reads no further, so the rest would look safe and do nothing.
    if password.len() > 72 {
        return Err(invalid("password_too_long", "password must be 72 characters or less"));
    }
    let has = |kind: fn(&u8) -> bool| password.as_bytes().iter().any(kind);
    if !(has(u8::is_ascii_uppercase) && has(u8::is_ascii_lowercase) && has(u8::is_ascii_digit)) {
        return Err(invalid("password_too_simple", "password must contain uppercase, lowercase, and digit"));
    }
    Ok(())
}

pub(super) fn check_twice(password: &str, again: &str) -> Result<()> {
    if password != again {
        return Err(invalid("passwords_differ", "password and confirm password do not match"));
    }
    Ok(())
}

pub fn email_taken() -> Error {
    invalid("email_taken", "email already registered")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emails_are_from_a_university_that_can_join() {
        for ending in ENDINGS {
            assert!(check_email(&format!("sari.putri{ending}")).is_ok());
        }
        assert!(check_email("sari.putri@binus.ac.id").is_ok());
        for wrong in
            ["", "@binus.ac.id", "sari@gmail.com", "sari@x@binus.ac.id", "sari@binus.ac.id.evil.com", "a b@binus.ac.id"]
        {
            assert!(check_email(wrong).is_err(), "{wrong}");
        }
        assert_eq!(clean_email("  Sari@BINUS.ac.id "), "sari@binus.ac.id");
    }

    #[test]
    fn passwords_need_three_kinds_of_letters() {
        assert!(check_password("Password12").is_ok());
        for wrong in ["Short1", "password12", "PASSWORD12", "Passwordab", &"Aa1".repeat(25)] {
            assert!(check_password(wrong).is_err(), "{wrong}");
        }
    }
}
