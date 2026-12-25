//! Settings from the environment. The server does not start when one that it needs is missing.

use std::{
    env,
    net::{IpAddr, Ipv4Addr},
    str::FromStr,
    time::Duration,
};

use ipnet::IpNet;
use sqlx::postgres::PgSslMode;

pub struct Config {
    /// Where the server listens. In a container that must be for everyone, so 127.0.0.1 is a choice.
    pub host: IpAddr,
    pub port: u16,
    pub db: Database,
    pub redis_addr: String,
    pub redis_password: String,
    pub jwt_secret: String,
    pub otp_secret: String,
    pub access_token_lasts: Duration,
    pub session_lasts: Duration,
    pub codes_per_day: i64,
    pub chat_master_key: [u8; 32],
    pub storage: Storage,
    pub smtp: Smtp,
    pub allowed_origins: Vec<String>,
    pub trusted_proxies: Vec<IpNet>,
    /// The cookie of the session is only sent over https, except in development.
    pub secure_cookie: bool,
    /// The folder with the built website. Empty when something else serves it.
    pub web_dir: String,
    pub admin: Admin,
    pub demo_password: Option<String>,
}

pub struct Database {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub name: String,
    pub ssl_mode: PgSslMode,
    pub max_connections: u32,
}

pub struct Storage {
    /// Another server that speaks S3, such as SeaweedFS. Empty means Tencent COS.
    pub endpoint: Option<String>,
    pub region: String,
    pub media_bucket: String,
    pub private_bucket: String,
    pub public_url: String,
    pub key_id: String,
    pub key: String,
}

pub struct Smtp {
    pub host: String,
    pub port: u16,
    /// Only a mailbox for development goes without. It also gets no password.
    pub encrypted: bool,
    pub username: String,
    pub password: String,
    /// The sender that people see.
    pub from: String,
}

pub struct Admin {
    pub email: String,
    pub password: String,
    pub name: String,
    pub username: String,
}

fn text(name: &str) -> String {
    env::var(name).unwrap_or_default().trim().to_owned()
}

fn needed(name: &str) -> Result<String, String> {
    Some(text(name)).filter(|value| !value.is_empty()).ok_or_else(|| format!("{name} is not set"))
}

fn value<T: FromStr>(name: &str, otherwise: T) -> Result<T, String> {
    match text(name) {
        value if value.is_empty() => Ok(otherwise),
        value => value.parse().map_err(|_| format!("{name}: {value:?} is not possible here")),
    }
}

/// A short secret can be guessed, and then anyone signs in as anyone.
fn long_enough(name: &str, secret: String) -> Result<String, String> {
    if secret.len() < 32 { Err(format!("{name} must have at least 32 characters")) } else { Ok(secret) }
}

/// Reads a time such as "15m", "1h" or "168h".
fn duration(name: &str, otherwise: Duration) -> Result<Duration, String> {
    let value = text(name);
    if value.is_empty() {
        return Ok(otherwise);
    }
    let amount = value.trim_end_matches(|c: char| !c.is_ascii_digit());
    let unit = &value[amount.len()..];
    let seconds = match unit {
        "s" => 1,
        "m" => 60,
        "h" => 60 * 60,
        "d" => 24 * 60 * 60,
        _ => 0,
    };
    match amount.parse::<u64>() {
        Ok(amount) if amount > 0 && seconds > 0 => Ok(Duration::from_secs(amount * seconds)),
        _ => Err(format!("{name}: {value:?} is not a time such as 15m, 1h or 7d")),
    }
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let jwt_secret = long_enough("JWT_SECRET", needed("JWT_SECRET")?)?;
        let allowed_origins: Vec<String> =
            needed("CORS_ALLOW_ORIGINS")?.split(',').map(|origin| origin.trim().to_owned()).collect();
        if allowed_origins.iter().any(|origin| origin == "*") {
            return Err("CORS_ALLOW_ORIGINS cannot be *, because requests carry the sign-in cookie".into());
        }
        let endpoint = Some(text("COS_ENDPOINT")).filter(|endpoint| !endpoint.is_empty());

        Ok(Self {
            host: value("HOST", Ipv4Addr::UNSPECIFIED.into())?,
            port: value("PORT", 8080)?,
            db: Database {
                host: needed("DB_HOST")?,
                port: value("DB_PORT", 5432)?,
                user: needed("DB_USER")?,
                password: text("DB_PASSWORD"),
                name: needed("DB_NAME")?,
                ssl_mode: value("DB_SSLMODE", PgSslMode::Prefer)?,
                max_connections: value("DB_MAX_CONNS", 40)?.max(6),
            },
            redis_addr: needed("REDIS_ADDR")?,
            redis_password: text("REDIS_PASSWORD"),
            otp_secret: match text("OTP_HMAC_SECRET") {
                secret if secret.is_empty() => jwt_secret.clone(),
                secret => long_enough("OTP_HMAC_SECRET", secret)?,
            },
            jwt_secret,
            access_token_lasts: duration("JWT_ACCESS_TOKEN_DURATION", Duration::from_secs(60 * 60))?,
            session_lasts: duration("JWT_SESSION_DURATION", Duration::from_secs(7 * 24 * 60 * 60))?,
            codes_per_day: value("CODES_PER_DAY", 1800)?,
            chat_master_key: chat_master_key(&needed("CHAT_MASTER_KEY")?)?,
            storage: Storage {
                region: needed("COS_REGION")?,
                media_bucket: needed("COS_BUCKET_MEDIA")?,
                private_bucket: needed("COS_BUCKET_PRIVATE")?,
                public_url: needed("COS_CDN_BASE_URL")?.trim_end_matches('/').to_owned(),
                key_id: needed("COS_SECRET_ID")?,
                key: needed("COS_SECRET_KEY")?,
                endpoint,
            },
            smtp: Smtp {
                host: text("SMTP_HOST"),
                port: value("SMTP_PORT", 587)?,
                encrypted: text("SMTP_TLS") != "off",
                username: text("SMTP_USERNAME"),
                password: text("SMTP_PASSWORD"),
                from: Some(text("SMTP_FROM")).filter(|from| !from.is_empty()).unwrap_or_else(|| text("SMTP_USERNAME")),
            },
            secure_cookie: allowed_origins.iter().all(|origin| origin.starts_with("https://")),
            allowed_origins,
            trusted_proxies: proxies(&text("TRUSTED_PROXIES"))?,
            web_dir: text("WEB_DIR"),
            admin: Admin {
                email: text("ADMIN_EMAIL").to_lowercase(),
                password: text("ADMIN_PASSWORD"),
                name: text("ADMIN_NAME"),
                username: text("ADMIN_USERNAME"),
            },
            demo_password: (text("SEED_DEV") == "true").then(|| text("SEED_DEV_PASSWORD")),
        })
    }
}

/// 32 bytes, as they are or as base64.
fn chat_master_key(value: &str) -> Result<[u8; 32], String> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    STANDARD
        .decode(value)
        .ok()
        .and_then(|key| key.try_into().ok())
        .or_else(|| value.as_bytes().try_into().ok())
        .ok_or_else(|| "CHAT_MASTER_KEY must be 32 bytes, so messages cannot be read or sent".into())
}

fn proxies(value: &str) -> Result<Vec<IpNet>, String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(|entry| {
            entry
                .parse::<IpNet>()
                .or_else(|_| entry.parse::<std::net::IpAddr>().map(IpNet::from))
                .map_err(|_| format!("TRUSTED_PROXIES: {entry:?} is not an address"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proxies_are_addresses_or_networks() {
        assert_eq!(proxies("10.0.0.0/8, 192.168.1.4").unwrap().len(), 2);
        assert!(proxies("").unwrap().is_empty());
        assert!(proxies("load-balancer").is_err());
    }

    #[test]
    fn a_wrong_setting_stops_the_start() {
        // SAFETY: no other test reads this name.
        unsafe { env::set_var("TEST_VALUE", "verify-ful") };
        assert!(value("TEST_VALUE", PgSslMode::Prefer).is_err());
        unsafe { env::set_var("TEST_VALUE", "verify-full") };
        assert!(matches!(value("TEST_VALUE", PgSslMode::Prefer), Ok(PgSslMode::VerifyFull)));
        assert!(long_enough("X", "short".into()).is_err());
    }

    #[test]
    fn times_have_a_unit() {
        // SAFETY: no other test reads this name.
        unsafe { env::set_var("TEST_DURATION", "90m") };
        assert_eq!(duration("TEST_DURATION", Duration::ZERO), Ok(Duration::from_secs(5400)));
        unsafe { env::set_var("TEST_DURATION", "90") };
        assert!(duration("TEST_DURATION", Duration::ZERO).is_err());
    }

    #[test]
    fn the_key_of_messages_has_32_bytes() {
        assert_eq!(chat_master_key(&"a".repeat(32)).unwrap(), [b'a'; 32]);
        assert_eq!(chat_master_key("YWFhYWFhYWFhYWFhYWFhYWFhYWFhYWFhYWFhYWFhYWE=").unwrap(), [b'a'; 32]);
        assert!(chat_master_key("short").is_err());
    }
}
