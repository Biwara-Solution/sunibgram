use super::{kind::Kind, tell::announce};
use crate::{app::App, platform::error::Result};

/// Reminds people one day before an event that they joined earlier than that.
pub async fn remind_of_events(app: App) -> Result<()> {
    let told = sqlx::query_scalar!(
        "WITH found AS (
            UPDATE event_participants p SET reminded_for = e.start_time FROM events e
            WHERE e.id = p.event_id AND e.status = 'approved'
                AND e.start_time > now() AND e.start_time <= now() + interval '1 day'
                AND p.joined_at < e.start_time - interval '1 day' AND p.reminded_for IS DISTINCT FROM e.start_time
            RETURNING e.user_id AS organiser, p.user_id AS recipient, e.id AS event
        )
        INSERT INTO notifications (type, sender_user_id, recipient_user_id, event_id)
        SELECT 'event_reminder', organiser, recipient, event FROM found
        ON CONFLICT (event_id, type, recipient_user_id) WHERE event_id IS NOT NULL
            DO UPDATE SET created_at = EXCLUDED.created_at
        RETURNING recipient_user_id"
    )
    .fetch_all(&app.write)
    .await?;
    announce(&app, &told, Kind::EventReminder, None).await;
    Ok(())
}
