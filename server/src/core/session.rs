//! Who is asking. A browser keeps the secret of its session in a cookie. The app gets a short access
//! token for it, and sends that with every request.

use std::time::Duration;

use chrono::{DateTime, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use rand::RngExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::error::{Result, internal};
use crate::app::App;

const ISSUER: &str = "sunibgram-api";
const COPY_LASTS: Duration = Duration::from_secs(5 * 60);
/// A session that is used stays open, but never longer than this.
const LONGEST: chrono::Duration = chrono::Duration::days(90);

pub const ADMIN: &str = "admin";

/// What an access token says. The website reads these names too.
#[derive(Clone, Serialize, Deserialize)]
pub struct Claims {
    pub user_id: i64,
    pub username: String,
    pub email: String,
    pub role_id: i64,
    pub role_name: String,
    /// The id of the session, which is a hash. Nobody can sign in with it.
    pub sid: String,
    pub iss: String,
    pub iat: i64,
    pub exp: i64,
}

pub fn sign(app: &App, mut claims: Claims) -> Result<String> {
    claims.iss = ISSUER.into();
    claims.iat = Utc::now().timestamp();
    claims.exp = claims.iat + app.config.access_token_lasts.as_secs() as i64;
    let key = EncodingKey::from_secret(app.config.jwt_secret.as_bytes()).map_err(internal)?;
    encode(&Header::default(), &claims, &key).map_err(internal)
}

/// None for a token that is false, too old or from someone else.
pub fn read_token(secret: &str, token: &str) -> Option<Claims> {
    let mut rules = Validation::new(Algorithm::HS256);
    rules.leeway = 0;
    rules.set_issuer(&[ISSUER]);
    rules.set_required_spec_claims(&["exp", "iss"]);
    let key = DecodingKey::from_secret(secret.as_bytes()).ok()?;
    Some(decode::<Claims>(token, &key, &rules).ok()?.claims)
}

pub fn new_secret() -> String {
    hex::encode(rand::rng().random::<[u8; 32]>())
}

/// The id of a session is a hash of its secret, so a copy of the database signs nobody in.
pub fn id_of(secret: &str) -> String {
    hex::encode(Sha256::digest(secret.as_bytes()))
}

/// Slow on purpose, so it does not hold up other requests.
pub async fn hash_password(password: &str) -> Result<String> {
    let password = password.to_owned();
    tokio::task::spawn_blocking(move || bcrypt::hash(password, 10)).await.map_err(internal)?.map_err(internal)
}

pub async fn password_fits(password: &str, hash: &str) -> Result<bool> {
    let (password, hash) = (password.to_owned(), hash.to_owned());
    Ok(tokio::task::spawn_blocking(move || bcrypt::verify(password, &hash)).await.map_err(internal)?.unwrap_or(false))
}

fn key(id: &str) -> String {
    format!("session:{id}")
}

/// Opens a session. False when an admin closed the account.
pub async fn open(app: &App, user: i64, id: &str) -> Result<bool> {
    let until = Utc::now() + app.config.session_lasts;
    // The lock makes a sign-in wait for an admin who closes the account at the same moment.
    let opened = sqlx::query!(
        "INSERT INTO sessions (id, user_id, valid_until)
         SELECT $1, user_id, $2 FROM users WHERE user_id = $3 AND closed_at IS NULL FOR SHARE",
        id,
        until,
        user
    )
    .execute(&app.write)
    .await?;
    Ok(opened.rows_affected() == 1)
}

/// The person of an open session.
pub async fn find(app: &App, id: &str) -> Result<Option<i64>> {
    if let Some(user) = app.cache.get::<i64>(&key(id)).await {
        return Ok(Some(user).filter(|user| *user != 0));
    }
    let user = sqlx::query_scalar!("SELECT user_id FROM sessions WHERE id = $1 AND valid_until > now()", id)
        .fetch_optional(&app.read)
        .await?;
    if let Some(user) = user {
        // Not over what `forget` wrote: it can have ended while this read it.
        let _ = app.cache.set_new(&key(id), &user, COPY_LASTS).await;
    }
    Ok(user)
}

/// The person of an open session, which now lasts as long as a new one.
pub async fn renew(app: &App, id: &str) -> Result<Option<i64>> {
    let until: DateTime<Utc> = Utc::now() + app.config.session_lasts;
    Ok(sqlx::query_scalar!(
        "UPDATE sessions SET valid_until = LEAST($1, created_at + make_interval(days => $2))
         WHERE id = $3 AND valid_until > now() RETURNING user_id",
        until,
        LONGEST.num_days() as i32,
        id
    )
    .fetch_optional(&app.write)
    .await?)
}

pub async fn end(app: &App, id: &str) -> Result<()> {
    sqlx::query!("DELETE FROM sessions WHERE id = $1", id).execute(&app.write).await?;
    forget(app, vec![id.to_owned()]).await;
    Ok(())
}

/// Signs someone out everywhere, or everywhere but here.
pub async fn end_all(app: &App, user: i64, except: &str) -> Result<()> {
    let ended = sqlx::query_scalar!("DELETE FROM sessions WHERE user_id = $1 AND id <> $2 RETURNING id", user, except)
        .fetch_all(&app.write)
        .await?;
    forget(app, ended).await;
    Ok(())
}

/// Writes 0 over the copies and closes the live connections. Without Redis a copy can come back with
/// it, for five minutes at most.
pub async fn forget(app: &App, ids: Vec<String>) {
    for id in &ids {
        if let Err(error) = app.cache.set(&key(id), &0, COPY_LASTS).await {
            tracing::warn!("a session ended, but its copy stays for up to {COPY_LASTS:?}: {error}");
        }
    }
    app.live.end_sessions(ids).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token(secret: &str, issuer: &str, lasts: i64) -> String {
        let claims = Claims {
            user_id: 7,
            username: "sari".into(),
            email: "sari@binus.ac.id".into(),
            role_id: 1,
            role_name: "user".into(),
            sid: "hash".into(),
            iss: issuer.into(),
            iat: 0,
            exp: Utc::now().timestamp() + lasts,
        };
        encode(&Header::default(), &claims, &EncodingKey::from_secret(secret.as_bytes()).unwrap()).unwrap()
    }

    #[test]
    fn only_our_own_tokens_count() {
        assert_eq!(read_token("secret", &token("secret", ISSUER, 60)).unwrap().user_id, 7);
        assert!(read_token("secret", &token("other", ISSUER, 60)).is_none(), "another secret");
        assert!(read_token("secret", &token("secret", "someone", 60)).is_none(), "another issuer");
        assert!(read_token("secret", &token("secret", ISSUER, -5)).is_none(), "too old");
        // {"alg":"none","typ":"JWT"}
        let unsigned = token("secret", ISSUER, 60);
        let unsigned = format!("eyJhbGciOiJub25lIiwidHlwIjoiSldUIn0.{}.", unsigned.split('.').nth(1).unwrap());
        assert!(read_token("secret", &unsigned).is_none(), "no signature");
    }
}
