use crate::platform::{
    error::{Result, invalid},
    text,
};

const GIF_MOST: usize = 2000;

/// Only GIFs from Klipy. Every reader's app loads this address, so nothing that a browser could read as
/// another server gets through.
pub fn check_gif(url: &str) -> Result<()> {
    let wrong = |message: &str| invalid("bad_gif", message);
    if text::length(url) > GIF_MOST {
        return Err(wrong("gifURL must be 2000 characters or less"));
    }
    let rest = url.strip_prefix("https://").filter(|_| !url.contains(|c: char| c.is_whitespace() || c.is_control()));
    let host = rest.and_then(|rest| rest.split(['/', '?', '#']).next()).filter(|host| {
        !host.is_empty() && host.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':'))
    });
    let Some(host) = host else { return Err(wrong("gif_url must be a valid HTTPS URL")) };
    let host = host.split(':').next().unwrap_or_default().to_ascii_lowercase();
    if host == "klipy.com" || host.ends_with(".klipy.com") {
        return Ok(());
    }
    Err(wrong("gif_url must be from Klipy"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gif_comes_from_klipy_only() {
        for url in ["https://klipy.com/a.gif", "https://Static.KLIPY.com:443/a.gif?x=1"] {
            assert!(check_gif(url).is_ok(), "{url}");
        }
        for url in [
            "http://klipy.com/a.gif",
            "https://evil.com/klipy.com",
            "https://evilklipy.com/a.gif",
            "https://klipy.com.evil.com/a.gif",
            "https://evil.com\\.klipy.com/a.gif",
            "https://evil.com\\@media.klipy.com/a.gif",
            "https://klipy.com@evil.com/a.gif",
            "https://evil.com#.klipy.com",
            "https://",
        ] {
            assert!(check_gif(url).is_err(), "{url}");
        }
    }
}
