use super::leaving::{forget, give_communities_an_admin};
use crate::{app::App, features::posts, platform::error::Result};
use chrono::{DateTime, Utc};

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

/// Posts of others that lose a like, a save, a repost, a reply or a vote.
const COUNTED: &str = "SELECT thread_id FROM likes WHERE user_id = $1
    UNION SELECT thread_id FROM bookmarks WHERE user_id = $1
    UNION SELECT original_thread_id FROM threads WHERE user_id = $1 AND type = 'REPOST'
    UNION SELECT parent_id FROM threads WHERE user_id = $1 AND type = 'REPLY' AND parent_id IS NOT NULL
    UNION SELECT p.thread_id FROM thread_poll_votes v JOIN thread_polls p ON p.poll_id = v.poll_id WHERE v.user_id = $1";

/// False when the person came back in the last moment.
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
    let counted: Vec<i64> = sqlx::query_scalar(COUNTED).bind(user).fetch_all(&mut *change).await?;
    for query in DELETE {
        sqlx::query(*query).bind(user).execute(&mut *change).await?;
    }
    change.commit().await?;
    posts::forget(app, &counted).await;
    forget(app, user).await;
    Ok(true)
}
