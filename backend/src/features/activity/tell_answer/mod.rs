//! Notices that nobody may miss: they are saved together with the change they are about.

use super::{kind::Kind, tell::announce};
use crate::app::App;
use sqlx::PgConnection;
use uuid::Uuid;

/// Saved, but the open apps do not know it yet.
#[must_use = "call `announce` after the change is saved"]
pub struct Saved {
    kind: Kind,
    actor: Option<i64>,
    to: Vec<i64>,
}

impl Saved {
    pub async fn announce(self, app: &App) {
        announce(app, &self.to, self.kind, self.actor).await;
    }
}

/// About a campus event: to its organiser, or for a cancelled one to those who joined.
pub async fn save_about_event(change: &mut PgConnection, kind: Kind, event: Uuid) -> sqlx::Result<Saved> {
    let to = sqlx::query_scalar!(
        "INSERT INTO notifications (type, sender_user_id, recipient_user_id, event_id)
        SELECT $2, e.user_id, who.id, e.id FROM events e
        CROSS JOIN LATERAL (
            SELECT e.user_id AS id WHERE $2 <> 'event_cancelled'
            UNION ALL SELECT p.user_id FROM event_participants p
                WHERE $2 = 'event_cancelled' AND p.event_id = e.id AND p.user_id <> e.user_id
        ) who
        WHERE e.id = $1
        ON CONFLICT (event_id, type, recipient_user_id) WHERE event_id IS NOT NULL
            DO UPDATE SET created_at = EXCLUDED.created_at
        RETURNING recipient_user_id",
        event,
        kind.name()
    )
    .fetch_all(change)
    .await?;
    Ok(Saved { kind, actor: None, to })
}

/// To the owner of a private account, unless they muted the one who asks.
pub async fn save_follow_request(change: &mut PgConnection, from: i64, owner: i64) -> sqlx::Result<Saved> {
    let kind = Kind::FollowRequest;
    let to = sqlx::query_scalar!(
        "INSERT INTO notifications (type, sender_user_id, recipient_user_id, reference_id)
        SELECT $3, $1, $2, $2
        WHERE NOT EXISTS (SELECT 1 FROM user_mutes WHERE user_id = $2 AND muted_user_id = $1)
        ON CONFLICT (recipient_user_id, type, reference_id, sender_user_id) WHERE type NOT IN ('like', 'repost')
            DO UPDATE SET created_at = EXCLUDED.created_at
        RETURNING recipient_user_id",
        from,
        owner,
        kind.name()
    )
    .fetch_all(change)
    .await?;
    Ok(Saved { kind, actor: Some(from), to })
}

/// To the author of a reported post.
pub async fn save_post_removed(change: &mut PgConnection, report: Uuid) -> sqlx::Result<Saved> {
    let kind = Kind::PostRemoved;
    let to = sqlx::query_scalar!(
        "INSERT INTO notifications (type, sender_user_id, recipient_user_id, report_id)
        SELECT $2, r.reported_user_id, r.reported_user_id, r.id FROM reports r
        WHERE r.id = $1 AND r.reported_user_id IS NOT NULL RETURNING recipient_user_id",
        report,
        kind.name()
    )
    .fetch_all(change)
    .await?;
    Ok(Saved { kind, actor: None, to })
}
