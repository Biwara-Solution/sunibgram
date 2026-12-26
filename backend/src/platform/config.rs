//! Settings from the environment. The server does not start when one that it needs is missing.

use std::{
    env,
    net::{IpAddr, Ipv4Addr},
    str::FromStr,
    time::Duration,
};

use ipnet::IpNet;
use sqlx::postgres::PgSslMode;

/// `APP_ENV`: whether real people and real money are behind this server.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Development,
    Production,
}

pub struct Config {
    pub mode: Mode,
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
    pub payment: Payment,
    pub gifs: Gifs,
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

/// The payment gateway of Biwara. Test and live have the same address, and the key decides which one it is.
pub struct Payment {
    pub url: String,
    /// The key of the current mode only.
    pub api_key: String,
    /// Signs the events of both.
    pub webhook_secret: String,
}

/// KLIPY, where the GIFs come from.
pub struct Gifs {
    pub url: String,
    pub key: String,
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

/// Empty means development, so a forgotten setting never moves real money.
fn mode(value: &str) -> Result<Mode, String> {
    match value {
        "" | "development" => Ok(Mode::Development),
        "production" => Ok(Mode::Production),
        other => Err(format!("APP_ENV: {other:?} is not development or production")),
    }
}

/// Never repeats a key in the error: that goes to the log.
fn payment_key(mode: Mode, test: String, live: String) -> Result<String, String> {
    for (name, key, start) in [("PAYMENT_TEST_API_KEY", &test, "sk_test_"), ("PAYMENT_LIVE_API_KEY", &live, "sk_live_")]
    {
        if !key.is_empty() && !key.starts_with(start) {
            return Err(format!("{name} must start with {start}"));
        }
    }
    Ok(if mode == Mode::Production { live } else { test })
}

/// What is only right on your own computer.
fn safe_for_mode(config: &Config) -> Result<(), String> {
    if config.mode == Mode::Development {
        return Ok(());
    }
    let wrong = [
        (config.demo_password.is_some(), "SEED_DEV cannot be true"),
        (!config.smtp.encrypted, "SMTP_TLS cannot be off"),
        (config.storage.endpoint.is_some(), "COS_ENDPOINT must be empty"),
        (!config.secure_cookie, "CORS_ALLOW_ORIGINS must start with https://"),
    ];
    match wrong.iter().find(|(is_wrong, _)| *is_wrong) {
        Some((_, reason)) => Err(format!("{reason} when APP_ENV is production")),
        None => Ok(()),
    }
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let mode = mode(&text("APP_ENV"))?;
        let jwt_secret = long_enough("JWT_SECRET", needed("JWT_SECRET")?)?;
        let allowed_origins: Vec<String> =
            needed("CORS_ALLOW_ORIGINS")?.split(',').map(|origin| origin.trim().to_owned()).collect();
        if allowed_origins.iter().any(|origin| origin == "*") {
            return Err("CORS_ALLOW_ORIGINS cannot be *, because requests carry the sign-in cookie".into());
        }
        let endpoint = Some(text("COS_ENDPOINT")).filter(|endpoint| !endpoint.is_empty());

        let config = Self {
            mode,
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
            payment: Payment {
                url: text("PAYMENT_API_URL").trim_end_matches('/').to_owned(),
                api_key: payment_key(mode, text("PAYMENT_TEST_API_KEY"), text("PAYMENT_LIVE_API_KEY"))?,
                webhook_secret: text("PAYMENT_WEBHOOK_SECRET"),
            },
            gifs: Gifs { url: "https://api.klipy.com/api/v1".into(), key: text("KLIPY_API_KEY") },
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
        };
        safe_for_mode(&config)?;
        Ok(config)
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
    fn only_two_modes_and_development_when_empty() {
        assert_eq!(mode(""), Ok(Mode::Development));
        assert_eq!(mode("development"), Ok(Mode::Development));
        assert_eq!(mode("production"), Ok(Mode::Production));
        assert!(mode("prod").is_err());
    }

    #[test]
    fn each_mode_has_its_own_payment_key() {
        let key = |mode, test: &str, live: &str| payment_key(mode, test.into(), live.into());
        assert_eq!(key(Mode::Development, "sk_test_a", "sk_live_b"), Ok("sk_test_a".into()));
        assert_eq!(key(Mode::Production, "sk_test_a", "sk_live_b"), Ok("sk_live_b".into()));
        assert_eq!(key(Mode::Production, "sk_test_a", ""), Ok(String::new()));
        let swapped = key(Mode::Development, "sk_live_b", "sk_test_a").unwrap_err();
        assert!(!swapped.contains("sk_live_b"));
        assert!(key(Mode::Development, "", "sk_test_a").is_err());
    }

    #[test]
    fn production_refuses_settings_of_your_own_computer() {
        // SAFETY: no other test reads these names.
        let set = |name: &str, value: &str| unsafe { env::set_var(name, value) };
        for name in ["DB_HOST", "DB_USER", "DB_NAME", "REDIS_ADDR", "COS_REGION", "COS_BUCKET_MEDIA"] {
            set(name, "x");
        }
        for name in ["COS_BUCKET_PRIVATE", "COS_CDN_BASE_URL", "COS_SECRET_ID", "COS_SECRET_KEY"] {
            set(name, "x");
        }
        set("JWT_SECRET", &"a".repeat(32));
        set("CHAT_MASTER_KEY", &"a".repeat(32));
        set("CORS_ALLOW_ORIGINS", "https://sunibgram.com");
        set("APP_ENV", "production");
        assert!(Config::from_env().is_ok());

        for (name, unsafe_value, safe_value) in [
            ("SEED_DEV", "true", ""),
            ("SMTP_TLS", "off", ""),
            ("COS_ENDPOINT", "http://127.0.0.1:8333", ""),
            ("CORS_ALLOW_ORIGINS", "http://localhost:3000", "https://sunibgram.com"),
        ] {
            set(name, unsafe_value);
            assert!(Config::from_env().err().is_some_and(|error| error.starts_with(name)), "{name}");
            set("APP_ENV", "development");
            assert!(Config::from_env().is_ok(), "{name}");
            set("APP_ENV", "production");
            set(name, safe_value);
        }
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
