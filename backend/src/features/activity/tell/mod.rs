use super::kind::Kind;
use crate::{
    app::App,
    features::people::privacy::wants,
    platform::{error::Result, text},
};
use serde_json::json;
use sqlx::AssertSqlSafe;
use std::{sync::LazyLock, time::Duration};
use tokio::sync::Semaphore;

/// At most this many notices are written at once. The rest wait, so a busy post never takes the database
/// connections that the pages need.
static WRITING: Semaphore = Semaphore::const_new(8);

/// How long to wait before each new try. A notice is saved in one step, so nobody gets it twice.
const TRY_AGAIN_AFTER: [u64; 3] = [1, 5, 30];

#[derive(Debug)]
enum Notice {
    /// About a post, a community or a person.
    About { kind: Kind, sender: i64, reference: i64, to: Vec<i64> },
    /// The people whose usernames are in a text. The one in `told` already got a notice about it.
    Mentioned { kind: Kind, sender: i64, reference: i64, names: Vec<String>, told: Option<i64> },
}

/// Tells people after the request was answered. Nobody hears about what they did themselves, or from
/// someone they blocked or muted.
pub fn tell(app: &App, kind: Kind, sender: i64, reference: i64, to: impl IntoIterator<Item = i64>) {
    send(app, Notice::About { kind, sender, reference, to: to.into_iter().collect() });
}

pub fn tell_mentioned(app: &App, kind: Kind, sender: i64, reference: i64, content: &str, told: Option<i64>) {
    let mut names = text::mentions(content);
    // "@all" means everyone who is invited to a community event.
    names.retain(|name| name != "all");
    if !names.is_empty() {
        send(app, Notice::Mentioned { kind, sender, reference, names, told });
    }
}

/// The server waits for this when it stops.
fn send(app: &App, notice: Notice) {
    let working = app.clone();
    app.tasks.spawn(async move {
        for wait in TRY_AGAIN_AFTER.into_iter().map(Some).chain([None]) {
            if notice.save(&working).await.is_ok() {
                return;
            }
            let Some(wait) = wait else { break };
            tokio::time::sleep(Duration::from_secs(wait)).await;
        }
        tracing::error!("a notice is lost: {notice:?}");
    });
}

/// Tells the open apps only that something is new. They ask for the list when it is on screen, so many
/// likes at once do not send the same row again and again.
pub(super) async fn announce(app: &App, to: &[i64], kind: Kind, actor: Option<i64>) {
    let mut news = json!({ "type": kind.name() });
    if let Some(actor) = actor {
        news["actor_id"] = actor.into();
    }
    app.live.send(to, "notification:new", news).await;
}

impl Notice {
    async fn save(&self, app: &App) -> Result<()> {
        let _turn = WRITING.acquire().await;
        match self {
            Notice::About { kind, sender, reference, to } => save_about(app, *kind, *sender, *reference, to).await,
            Notice::Mentioned { kind, sender, reference, names, told } => {
                let mut to = sqlx::query_scalar!(
                    "SELECT u.user_id FROM users u WHERE lower(u.user_name) = ANY($1) AND u.delete_after IS NULL
                        -- Only the admins and the guests of a community event know about it.
                        AND ($2 <> 'community_event_mention'
                            OR EXISTS (SELECT 1 FROM community_event_guests g
                                WHERE g.community_event_id = $3 AND g.user_id = u.user_id)
                            OR EXISTS (SELECT 1 FROM community_events e
                                JOIN community_members m ON m.community_id = e.community_id AND m.role = 'ADMIN'
                                WHERE e.id = $3 AND m.user_id = u.user_id))",
                    names,
                    kind.name(),
                    *reference
                )
                .fetch_all(&app.write)
                .await?;
                to.retain(|id| Some(*id) != *told);
                save_about(app, *kind, *sender, *reference, &to).await
            }
        }
    }
}

async fn save_about(app: &App, kind: Kind, sender: i64, reference: i64, to: &[i64]) -> Result<()> {
    // A post has one row for all its likes and one for all its reposts.
    static SAVE: LazyLock<[String; 2]> = LazyLock::new(|| {
        [
            "(recipient_user_id, type, reference_id) WHERE type IN ('like', 'repost')",
            "(recipient_user_id, type, reference_id, sender_user_id) WHERE type NOT IN ('like', 'repost')",
        ]
        .map(|once| {
            // Editing a text looks for mentions again. People who were already told keep the row they have.
            format!(
                "INSERT INTO notifications (type, sender_user_id, recipient_user_id, reference_id)
                SELECT $1, $2, u.user_id, $3 FROM users u
                WHERE u.user_id = ANY($4) AND u.user_id <> $2 AND {}
                    AND NOT ($1 = 'like' AND EXISTS (
                        SELECT 1 FROM user_settings s WHERE s.user_id = u.user_id AND NOT s.like_notices))
                ORDER BY u.user_id
                ON CONFLICT {once} DO UPDATE
                    SET sender_user_id = EXCLUDED.sender_user_id, created_at = EXCLUDED.created_at
                    WHERE notifications.type <> 'mention'
                RETURNING recipient_user_id",
                wants("u.user_id", "$2")
            )
        })
    });
    if to.is_empty() {
        return Ok(());
    }
    let [together, each] = &*SAVE;
    let save = if matches!(kind, Kind::Like | Kind::Repost) { together } else { each };
    let told: Vec<i64> = sqlx::query_scalar(AssertSqlSafe(save.as_str()))
        .bind(kind.name())
        .bind(sender)
        .bind(reference)
        .bind(to)
        .fetch_all(&app.write)
        .await?;
    announce(app, &told, kind, Some(sender)).await;
    Ok(())
}
