//! Emails wait in Redis, and a few workers send them. Codes go first: people wait for them, and they
//! stop working after ten minutes.

use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};
use html_escape::encode_safe;
use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Mailbox, header::ContentType},
    transport::smtp::authentication::Credentials,
};
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use tokio_util::{sync::CancellationToken, task::TaskTracker};

use super::{
    cache::{Cache, DAY},
    config::Smtp,
    error::Result,
    text::day_in_words,
};

const CODES: &str = "email:codes";
const OTHERS: &str = "email:queue";
const LATER: &str = "email:later";
/// Since when the mailbox refuses everything. Gone after an email that it took.
const FAILING: &str = "email:failing";

pub const CODE_LASTS: TimeDelta = TimeDelta::minutes(10);
/// An outage or a used-up daily limit of the mailbox passes. Codes are of no use by then.
const OTHER_LASTS: TimeDelta = TimeDelta::days(3);
/// About ten minutes in all.
const MOST_TRIES: u32 = 24;
const LONGEST_PAUSE: u64 = 30;
const WORKERS: usize = 5;

#[derive(Clone)]
pub struct Mail {
    cache: Cache,
    /// The mailbox and the sender. None when there is no mailbox.
    transport: Option<(AsyncSmtpTransport<Tokio1Executor>, Mailbox)>,
}

#[derive(Serialize, Deserialize)]
struct Waiting {
    to: String,
    subject: String,
    body: String,
    tries: u32,
    since: DateTime<Utc>,
    /// When the email is of no use any more. Only codes have it.
    until: Option<DateTime<Utc>>,
}

enum Failed {
    /// Sending again will not help.
    NoSuchPerson(String),
    Now(String),
}

impl Mail {
    pub fn new(config: &Smtp, cache: Cache) -> std::result::Result<Self, String> {
        let transport = if config.host.is_empty() {
            tracing::warn!("SMTP_HOST is empty: no email will arrive, so nobody can sign up");
            None
        } else {
            let builder = if !config.encrypted {
                AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&config.host)
            } else {
                AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&config.host)
                    .map_err(|error| format!("SMTP_HOST: {error}"))?
                    .credentials(Credentials::new(config.username.clone(), config.password.clone()))
            };
            let from = config.from.parse().map_err(|_| "SMTP_FROM, or SMTP_USERNAME without it, is not an address")?;
            Some((builder.port(config.port).timeout(Some(Duration::from_secs(30))).build(), from))
        };
        Ok(Self { cache, transport })
    }

    /// How many emails wait.
    pub async fn waiting(&self) -> Option<i64> {
        self.cache.waiting(&[CODES, OTHERS, LATER]).await.ok()
    }

    /// Whether the mailbox takes emails. A few wait now and then, and many mean that it does not. Codes never
    /// pile up, because they end after ten minutes, so five minutes without any success count too.
    pub async fn works(&self) -> bool {
        let since: Option<DateTime<Utc>> = self.cache.get(FAILING).await;
        since.is_none_or(|since| Utc::now() - since < TimeDelta::minutes(5))
            && self.waiting().await.is_some_and(|waiting| waiting <= 50)
    }

    /// Tries again what could not be sent.
    pub async fn retry_later(&self) -> Result<()> {
        Ok(self.cache.move_all(LATER, OTHERS).await?)
    }

    pub fn start(&self, tasks: &TaskTracker, stopping: &CancellationToken) {
        for _ in 0..WORKERS {
            let (mail, stopping) = (self.clone(), stopping.clone());
            tasks.spawn(async move { mail.work(stopping).await });
        }
    }

    async fn work(&self, stopping: CancellationToken) {
        while !stopping.is_cancelled() {
            let mut queue = match self.cache.own_connection().await {
                Ok(queue) => queue,
                Err(error) => {
                    tracing::warn!("emails wait, no queue: {error}");
                    tokio::select! {
                        () = stopping.cancelled() => return,
                        () = tokio::time::sleep(Duration::from_secs(3)) => continue,
                    }
                }
            };
            while !stopping.is_cancelled() {
                // A short wait, not cancelled half way: an email taken from the queue would be lost.
                let taken: Result<Option<(String, String)>, _> = queue.blpop(&[CODES, OTHERS][..], 2.0).await;
                match taken {
                    Ok(None) => {}
                    Ok(Some((_, text))) => match serde_json::from_str(&text) {
                        Ok(email) => self.handle(email, &stopping).await,
                        Err(error) => tracing::error!("an email in the queue cannot be read: {error}"),
                    },
                    Err(error) => {
                        tracing::warn!("emails wait, the queue does not answer: {error}");
                        tokio::time::sleep(Duration::from_secs(3)).await;
                        break;
                    }
                }
            }
        }
    }

    async fn handle(&self, mut email: Waiting, stopping: &CancellationToken) {
        if email.until.is_some_and(|until| Utc::now() > until) {
            tracing::warn!("email not sent in time: {:?}", email.subject);
            return;
        }
        let error = match self.send(&email).await {
            Ok(()) => return self.cache.delete(&[FAILING.to_owned()]).await,
            Err(Failed::NoSuchPerson(error)) => {
                tracing::warn!("email given up: {:?}: {error}", email.subject);
                return;
            }
            Err(Failed::Now(error)) => error,
        };
        let _ = self.cache.set_new(FAILING, &Utc::now(), DAY).await;
        email.tries += 1;
        tracing::warn!("email not sent, try {}: {error}", email.tries);
        let mut queue = if email.until.is_some() { CODES } else { OTHERS };
        if email.tries >= MOST_TRIES {
            if Utc::now() - email.since > OTHER_LASTS {
                tracing::error!("email given up: {:?}", email.subject);
                return;
            }
            email.tries = 0;
            queue = LATER;
        } else {
            // 2, 4, 8, 16, then 30 seconds.
            let pause = Duration::from_secs((1u64 << email.tries).min(LONGEST_PAUSE));
            tokio::select! {
                () = stopping.cancelled() => {}
                () = tokio::time::sleep(pause) => {}
            }
        }
        if let Err(error) = self.cache.push(queue, &email).await {
            tracing::error!("an email is lost, the queue did not take it back: {error}");
        }
    }

    async fn send(&self, email: &Waiting) -> std::result::Result<(), Failed> {
        let (transport, from) = self.transport.as_ref().ok_or_else(|| Failed::Now("SMTP_HOST is empty".into()))?;
        let message = Message::builder()
            .from(from.clone())
            .to(email.to.parse().map_err(|_| Failed::NoSuchPerson("not an email address".into()))?)
            .subject(&email.subject)
            .header(ContentType::TEXT_HTML)
            .body(email.body.clone())
            .map_err(|error| Failed::NoSuchPerson(error.to_string()))?;
        match transport.send(message).await {
            Ok(_) => Ok(()),
            Err(error) => {
                let code = error.status().map(|code| code.to_string()).unwrap_or_default();
                let text = error.to_string();
                Err(if no_such_person(&code, &text) { Failed::NoSuchPerson(text) } else { Failed::Now(text) })
            }
        }
    }

    async fn queue(&self, to: &str, subject: &str, body: String, until: Option<DateTime<Utc>>) -> Result<()> {
        let list = if until.is_some() { CODES } else { OTHERS };
        let email = Waiting { to: to.into(), subject: subject.into(), body, tries: 0, since: Utc::now(), until };
        Ok(self.cache.push(list, &email).await?)
    }

    async fn code(&self, to: &str, subject: &str, title: &str, text: &str, code: &str, end: &str) -> Result<()> {
        let body = page(&format!(
            r#"<h2>{title}</h2>
            <p>{text} It expires in <strong>10 minutes</strong>.</p>
            <div style="font-size:32px;font-weight:bold;letter-spacing:8px;padding:16px;background:#f4f4f4;text-align:center;border-radius:8px">{code}</div>
            <p style="color:#888;font-size:12px;margin-top:16px">{end}</p>"#
        ));
        self.queue(to, subject, body, Some(Utc::now() + CODE_LASTS)).await
    }

    pub async fn register_code(&self, to: &str, code: &str) -> Result<()> {
        self.code(
            to,
            "Your Sunibgram code",
            "Welcome to Sunibgram!",
            "Use the code below to verify your email and complete registration.",
            code,
            "If you didn't create an account, you can safely ignore this email.",
        )
        .await
    }

    pub async fn reset_code(&self, to: &str, code: &str) -> Result<()> {
        self.code(
            to,
            "Your password reset code",
            "Password Reset",
            "Use the code below to reset your password.",
            code,
            "If you didn't request a password reset, you can safely ignore this email.",
        )
        .await
    }

    pub async fn change_code(&self, to: &str, code: &str) -> Result<()> {
        self.code(
            to,
            "Your password change code",
            "Confirm Password Change",
            "Use the code below to change your password.",
            code,
            "If you didn't request a password change, please secure your account immediately.",
        )
        .await
    }

    /// It has no links. Mail scanners open every link, and one that ends a session would then end the
    /// new one at once.
    pub async fn login_alert(&self, to: &str, device: &str, ip: &str) -> Result<()> {
        const FONT: &str = "-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,Helvetica,Arial,sans-serif";
        const LOGO: &str = r##"<svg width="24" height="24" viewBox="0 0 384 512" fill="#0f1419" style="display:block"><path d="M236 0 L40 300 L190 300 L150 512 L344 224 L190 224 Z"/></svg>"##;
        let (device, ip) = (encode_safe(device), encode_safe(ip));
        let body = format!(
            r##"<table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="background:#ffffff;margin:0;padding:24px 0">
        <tr><td align="center">
        <table role="presentation" width="480" cellpadding="0" cellspacing="0" style="max-width:480px;width:100%;background:#ffffff;border:1px solid #eff3f4;border-radius:16px">
        <tr><td style="padding:32px 32px 28px 32px;font-family:{FONT}">
            <table role="presentation" cellpadding="0" cellspacing="0" style="margin-bottom:24px"><tr>
                <td style="vertical-align:middle;padding-right:8px;line-height:0;color:#0f1419">{LOGO}</td>
                <td style="vertical-align:middle;font-size:20px;font-weight:800;color:#0f1419;letter-spacing:-0.02em">Sunibgram</td>
            </tr></table>
            <div style="font-size:23px;font-weight:800;color:#0f1419;letter-spacing:-0.02em;line-height:1.3;margin-bottom:8px">New sign-in detected</div>
            <p style="font-size:15px;color:#536471;line-height:1.5;margin:0 0 20px 0">Someone just signed in to your Sunibgram account. If this was you, no action is needed.</p>
            <table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="background:#f7f9f9;border-radius:12px;margin:0 0 24px 0">
            <tr><td style="padding:14px 16px;font-family:{FONT};font-size:14px;color:#0f1419;line-height:1.6">
                <span style="color:#536471">Device</span><br>{device}<br>
                <span style="color:#536471">IP address</span><br>{ip}
            </td></tr></table>
            <p style="font-size:13px;color:#536471;line-height:1.5;margin:0">If you don't recognize this sign-in, <strong style="color:#0f1419">reset your password</strong> from the Sunibgram app to secure your account and sign out every device.</p>
        </td></tr></table>
        </td></tr></table>"##
        );
        self.queue(to, "New sign-in to your Sunibgram account", body, None).await
    }

    pub async fn deletion_planned(&self, to: &str, at: DateTime<Utc>) -> Result<()> {
        let day = day_in_words(at);
        let body = page(&format!(
            r#"<h2>Your account will be deleted</h2>
            <p>Nobody can see your Sunibgram account now. On <strong>{day}</strong> we delete it for good, with your posts, messages and photos.</p>
            <p>Do you want to keep it? Log in before that day.</p>
            <p style="color:#888;font-size:12px;margin-top:16px">Was this not you? Reset your password, then log in.</p>"#
        ));
        self.queue(to, "Your Sunibgram account will be deleted", body, None).await
    }

    /// The privacy law (UU 27/2022, article 45) asks for this one.
    pub async fn account_deleted(&self, to: &str) -> Result<()> {
        let body = page(
            "<h2>Your account is deleted</h2>
            <p>Your Sunibgram account is gone, with your posts, messages and photos. This cannot be undone.</p>
            <p>You can create a new account with this email address.</p>",
        );
        self.queue(to, "Your Sunibgram account is deleted", body, None).await
    }

    pub async fn account_closed(&self, to: &str, reason: &str) -> Result<()> {
        let reason = encode_safe(reason);
        let body = page(&format!(
            r#"<h2>Your account is closed</h2>
            <p>An admin closed your Sunibgram account because it broke our rules. Nobody can see it now, and you cannot log in.</p>
            <p style="padding:16px;background:#f4f4f4;border-radius:8px;white-space:pre-line">{reason}</p>
            <p>Do you think this is wrong? Write to sunibgram@gmail.com from this address.</p>"#
        ));
        self.queue(to, "Your Sunibgram account is closed", body, None).await
    }
}

fn page(inside: &str) -> String {
    format!(r#"<div style="font-family:sans-serif;max-width:480px;margin:auto">{inside}</div>"#)
}

/// Whether the mail server refuses this address for good. Codes that start with 5.4.5 are the sending
/// limit of Google and 5.7 its rules about the sender: those say nothing about this person.
fn no_such_person(code: &str, text: &str) -> bool {
    matches!(code, "550" | "551" | "553") && !text.contains("5.4.5") && !text.contains("5.7.")
}

#[cfg(test)]
mod tests {
    use super::no_such_person;

    #[test]
    fn a_full_mailbox_of_ours_is_not_a_wrong_address() {
        assert!(no_such_person("550", "5.1.1 The email account that you tried to reach does not exist"));
        assert!(!no_such_person("550", "5.4.5 Daily user sending limit exceeded"));
        assert!(!no_such_person("535", "5.7.8 Username and Password not accepted"));
        assert!(!no_such_person("421", "4.7.0 Try again later"));
    }
}
