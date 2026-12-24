//! Accounts that end. Someone who deletes their account is hidden at once and deleted 30 days later. An
//! admin can close an account, which hides it until an admin opens it again.

use axum::{Json, extract::State};
use axum_extra::extract::cookie::CookieJar;
use chrono::{DateTime, TimeDelta, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{PgConnection, Postgres, Transaction};
use uuid::Uuid;

use super::codes::WRONG;
use crate::{
    activity::{self, Kind},
    app::App,
    core::{
        error::{Result, invalid},
        http::{self, Me},
        session::{self, ADMIN},
        text,
    },
    people::{self, user_not_found},
};

/// The Privacy and Help pages and the window in Settings say 30 days too.
const WAIT: TimeDelta = TimeDelta::days(30);

#[derive(Deserialize)]
pub struct Password {
    password: String,
}

pub async fn start_deletion(
    State(app): State<App>,
    me: Me,
    jar: CookieJar,
    http::Json(sent): http::Json<Password>,
) -> Result<(CookieJar, Json<Value>)> {
    let attempt = format!("delete:{}", me.id);
    WRONG.allow(&app.cache, &attempt).await?;
    let account = sqlx::query!("SELECT email, password FROM users WHERE user_id = $1", me.id)
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(user_not_found)?;
    if !session::password_fits(&sent.password, &account.password).await? {
        return Err(invalid("wrong_password", "wrong password"));
    }
    WRONG.take_back(&app.cache, &attempt).await;
    let at = Utc::now() + WAIT;
    let mut change = hide(&app, me.id).await?;
    // An account that an admin closed stays closed.
    let marked = sqlx::query!("UPDATE users SET delete_after = $1 WHERE user_id = $2 AND closed_at IS NULL", at, me.id)
        .execute(&mut *change)
        .await?;
    if marked.rows_affected() == 0 {
        return Err(user_not_found());
    }
    hidden(&app, change, me.id).await?;
    if app.mail.deletion_planned(&account.email, at).await.is_err() {
        tracing::error!("the email about a planned deletion is not sent");
    }
    let answer = json!({ "message": "account deletion started", "delete_after": at });
    Ok((super::no_cookie(jar), Json(answer)))
}

/// For admins.
pub async fn close(app: &App, admin: i64, user: i64, reason: &str) -> Result<()> {
    let reason = reason.trim();
    if reason.is_empty() {
        return Err(invalid("reason_required", "write a reason"));
    }
    if text::length(reason) > 500 {
        return Err(invalid("reason_too_long", "the reason must be 500 characters or less"));
    }
    let email = sqlx::query_scalar!("SELECT email FROM users WHERE user_id = $1", user)
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(user_not_found)?;
    let mut change = hide(app, user).await?;
    let marked = sqlx::query!(
        "UPDATE users SET delete_after = '9999-01-01', closed_at = now(), closed_by = $1, closed_reason = $2
        WHERE user_id = $3 AND delete_after IS NULL AND role_id <> (SELECT role_id FROM roles WHERE name = $4)",
        admin,
        reason,
        user,
        ADMIN
    )
    .execute(&mut *change)
    .await?;
    if marked.rows_affected() == 0 {
        return Err(invalid("cannot_close", "this account cannot be closed"));
    }
    hidden(app, change, user).await?;
    if app.mail.account_closed(&email, reason).await.is_err() {
        tracing::error!("the email about a closed account is not sent");
    }
    Ok(())
}

pub async fn reopen(app: &App, user: i64) -> Result<()> {
    let opened = sqlx::query!(
        "UPDATE users SET delete_after = NULL, closed_at = NULL, closed_by = NULL, closed_reason = NULL
        WHERE user_id = $1 AND closed_at IS NOT NULL",
        user
    )
    .execute(&app.write)
    .await?;
    if opened.rows_affected() == 0 {
        return Err(invalid("not_closed", "this account is not closed"));
    }
    forget(app, user).await;
    Ok(())
}

/// Stops the deletion of an account. False when it is too late.
pub async fn keep(app: &App, user: i64) -> Result<bool> {
    let kept = sqlx::query!(
        "UPDATE users SET delete_after = NULL
        WHERE user_id = $1 AND closed_at IS NULL AND (delete_after IS NULL OR delete_after > now())",
        user
    )
    .execute(&app.write)
    .await?;
    forget(app, user).await;
    Ok(kept.rows_affected() == 1)
}

async fn forget(app: &App, user: i64) {
    people::forget(app, user).await;
    app.cache.forget_tags(&[people::FOUND.to_owned()]).await;
}

/// Begins to take an account out of sight. The caller marks it and then calls [`hidden`].
async fn hide(app: &App, user: i64) -> Result<Transaction<'static, Postgres>> {
    let mut change = app.write.begin().await?;
    // Locks every admin, so two admins who leave at the same moment are checked one after the other.
    let admins = sqlx::query_scalar!(
        "SELECT user_id FROM users WHERE role_id = (SELECT role_id FROM roles WHERE name = $1)
            AND delete_after IS NULL ORDER BY user_id FOR UPDATE",
        ADMIN
    )
    .fetch_all(&mut *change)
    .await?;
    if admins == [user] {
        return Err(invalid("only_admin", "you are the only admin of the app"));
    }
    Ok(change)
}

/// Communities get another admin, events that others joined are cancelled, and every device is signed out.
async fn hidden(app: &App, mut change: Transaction<'static, Postgres>, user: i64) -> Result<()> {
    give_communities_an_admin(&mut change, user).await?;
    let cancelled: Vec<Uuid> = sqlx::query_scalar!(
        "UPDATE events SET status = 'cancelled', updated_at = now()
        WHERE user_id = $1 AND status = 'approved' AND end_time > now() AND participant_count > 0 RETURNING id",
        user
    )
    .fetch_all(&mut *change)
    .await?;
    let ended = sqlx::query_scalar!("DELETE FROM sessions WHERE user_id = $1 RETURNING id", user)
        .fetch_all(&mut *change)
        .await?;
    change.commit().await?;
    session::forget(app, ended).await;
    forget(app, user).await;
    for event in cancelled {
        activity::tell_about_event(app, Kind::EventCancelled, event);
    }
    // Again: somebody can sign in up to the moment it is hidden.
    session::end_all(app, user, "").await
}

/// Picks the longest member where this person is the only admin that others can reach. Someone who is
/// leaving too is picked only when nobody else is there.
async fn give_communities_an_admin(db: &mut PgConnection, user: i64) -> Result<()> {
    sqlx::query!(
        "SELECT community_id FROM communities WHERE community_id IN (
            SELECT community_id FROM community_members WHERE user_id = $1 AND role = 'ADMIN')
        ORDER BY community_id FOR UPDATE",
        user
    )
    .fetch_all(&mut *db)
    .await?;
    sqlx::query!(
        "UPDATE community_members m SET role = 'ADMIN', admin_since = COALESCE(m.admin_since, now())
        FROM (
            SELECT DISTINCT ON (mine.community_id) mine.community_id, next.user_id
            FROM community_members mine
            JOIN community_members next ON next.community_id = mine.community_id AND next.user_id <> $1
            JOIN users person ON person.user_id = next.user_id
            WHERE mine.user_id = $1 AND mine.role = 'ADMIN' AND NOT EXISTS (
                SELECT 1 FROM community_members a JOIN users u ON u.user_id = a.user_id AND u.delete_after IS NULL
                WHERE a.community_id = mine.community_id AND a.role = 'ADMIN' AND a.user_id <> $1)
            ORDER BY mine.community_id, person.delete_after IS NULL DESC, next.joined_at, next.user_id
        ) heir
        WHERE m.community_id = heir.community_id AND m.user_id = heir.user_id",
        user
    )
    .execute(db)
    .await?;
    Ok(())
}

// Deleting --------------------------------------------------------------------------------------

/// These run in this order. The numbers of others go down first, because the rows that were counted go
/// with the account. The database deletes everything that points at it, and notes the files of what it
/// deletes for the job that empties the storage.
const DELETE: &[&str] = &[
    "UPDATE threads t SET like_count = GREATEST(t.like_count - 1, 0)
        FROM likes l WHERE l.user_id = $1 AND l.thread_id = t.thread_id",
    "UPDATE threads t SET bookmark_count = GREATEST(t.bookmark_count - 1, 0)
        FROM bookmarks b WHERE b.user_id = $1 AND b.thread_id = t.thread_id",
    "UPDATE threads t SET repost_count = GREATEST(t.repost_count - mine.n, 0)
        FROM (SELECT original_thread_id AS id, count(*) AS n FROM threads
            WHERE user_id = $1 AND type = 'REPOST' GROUP BY 1) mine WHERE mine.id = t.thread_id",
    "UPDATE threads t SET comment_count = GREATEST(t.comment_count - mine.n, 0)
        FROM (SELECT parent_id AS id, count(*) AS n FROM threads
            WHERE user_id = $1 AND type = 'REPLY' GROUP BY 1) mine WHERE mine.id = t.thread_id",
    "UPDATE thread_polls p SET total_votes = GREATEST(p.total_votes - 1, 0)
        FROM thread_poll_votes v WHERE v.user_id = $1 AND v.poll_id = p.poll_id",
    "UPDATE thread_poll_options o SET vote_count = GREATEST(o.vote_count - 1, 0)
        FROM thread_poll_votes v WHERE v.user_id = $1 AND v.option_id = o.option_id",
    "UPDATE users u SET follower_count = GREATEST(u.follower_count - 1, 0)
        FROM follows f WHERE f.follower_id = $1 AND f.following_id = u.user_id",
    "UPDATE users u SET following_count = GREATEST(u.following_count - 1, 0)
        FROM follows f WHERE f.following_id = $1 AND f.follower_id = u.user_id",
    "UPDATE events e SET participant_count = GREATEST(e.participant_count - 1, 0)
        FROM event_participants p WHERE p.user_id = $1 AND p.event_id = e.id",
    "UPDATE chat_rooms r SET member_count = GREATEST(r.member_count - 1, 0)
        FROM chat_room_members m WHERE m.user_id = $1 AND m.room_id = r.room_id",
    "UPDATE communities c SET member_count = GREATEST(c.member_count - 1, 0)
        FROM community_members m WHERE m.user_id = $1 AND m.community_id = c.community_id",
    "UPDATE community_events e SET comment_count = GREATEST(e.comment_count - mine.n, 0)
        FROM (SELECT community_event_id AS id, count(*) AS n FROM community_event_comments
            WHERE user_id = $1 GROUP BY 1) mine WHERE mine.id = e.id",
    // Communities and rooms in which nobody is left go too, and then the reposts of every post that goes.
    "CREATE TEMP TABLE empty_communities ON COMMIT DROP AS SELECT c.community_id FROM communities c
        WHERE (c.user_id = $1 OR EXISTS (
                SELECT 1 FROM community_members m WHERE m.community_id = c.community_id AND m.user_id = $1))
            AND NOT EXISTS (SELECT 1 FROM community_members m WHERE m.community_id = c.community_id AND m.user_id <> $1)",
    "DELETE FROM threads r USING threads t WHERE r.type = 'REPOST' AND r.original_thread_id = t.thread_id
        AND (t.user_id = $1 OR t.community_id IN (SELECT community_id FROM empty_communities))",
    "DELETE FROM communities WHERE community_id IN (SELECT community_id FROM empty_communities)",
    "DELETE FROM chat_rooms r USING chat_room_members mine WHERE mine.user_id = $1 AND r.room_id = mine.room_id
        AND NOT EXISTS (SELECT 1 FROM chat_room_members o WHERE o.room_id = mine.room_id AND o.user_id <> $1)",
    // The communities that stay belong to another admin now, and so do the events in them.
    "UPDATE communities c SET user_id = (SELECT m.user_id FROM community_members m
            WHERE m.community_id = c.community_id AND m.user_id <> $1
            ORDER BY m.role, m.admin_since, m.joined_at, m.user_id LIMIT 1) WHERE c.user_id = $1",
    "UPDATE community_events e SET created_by_user_id = c.user_id
        FROM communities c WHERE e.created_by_user_id = $1 AND c.community_id = e.community_id",
    "DELETE FROM verification_codes WHERE email = (SELECT email FROM users WHERE user_id = $1)",
    "DELETE FROM users WHERE user_id = $1",
];

/// Deletes the accounts whose 30 days are over.
pub async fn delete_due(app: App) -> Result<()> {
    let due =
        sqlx::query!("SELECT user_id, email FROM users WHERE delete_after <= now() ORDER BY delete_after, user_id")
            .fetch_all(&app.write)
            .await?;
    let mut result = Ok(());
    for account in due {
        match delete(&app, account.user_id).await {
            Ok(false) => {}
            Ok(true) => {
                if app.mail.account_deleted(&account.email).await.is_err() {
                    tracing::error!("the email about a deleted account is not sent");
                }
            }
            // The others still go. The job tries this one again.
            Err(error) => {
                tracing::error!("account {} is not deleted", account.user_id);
                result = Err(error);
            }
        }
    }
    result
}

/// False when the person came back in the last moment. Copies of posts and communities show the old
/// numbers until they end, five minutes later at most.
async fn delete(app: &App, user: i64) -> Result<bool> {
    let mut change = app.write.begin().await?;
    sqlx::query("SET LOCAL statement_timeout = '5min'").execute(&mut *change).await?;
    let due: Option<DateTime<Utc>> = sqlx::query_scalar!(
        r#"SELECT delete_after AS "at!" FROM users WHERE user_id = $1 AND delete_after <= now() FOR UPDATE"#,
        user
    )
    .fetch_optional(&mut *change)
    .await?;
    if due.is_none() {
        return Ok(false);
    }
    // Again, because people may have joined or left in the meantime.
    give_communities_an_admin(&mut change, user).await?;
    for query in DELETE {
        sqlx::query(*query).bind(user).execute(&mut *change).await?;
    }
    change.commit().await?;
    forget(app, user).await;
    Ok(true)
}
