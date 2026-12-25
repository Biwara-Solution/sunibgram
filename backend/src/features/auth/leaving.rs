use crate::{
    app::App,
    features::{
        activity::{self, kind::Kind},
        people,
    },
    platform::{
        error::{Result, invalid},
        session::{self, ADMIN},
    },
};
use sqlx::{PgConnection, Postgres, Transaction};
use uuid::Uuid;

pub(super) async fn forget(app: &App, user: i64) {
    people::forget(app, &[user]).await;
    app.cache.forget_tags(&[people::FOUND.to_owned()]).await;
}

/// Begins to take an account out of sight. The caller marks it and then calls [`hidden`].
pub(super) async fn hide(app: &App, user: i64) -> Result<Transaction<'static, Postgres>> {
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
/// `email` queues what the person is told. It goes before the end of the change, so nobody is hidden without
/// a word.
pub(super) async fn hidden(
    app: &App,
    mut change: Transaction<'static, Postgres>,
    user: i64,
    email: impl Future<Output = Result<()>>,
) -> Result<()> {
    give_communities_an_admin(&mut change, user).await?;
    let cancelled: Vec<Uuid> = sqlx::query_scalar!(
        "UPDATE events SET status = 'cancelled', updated_at = now()
        WHERE user_id = $1 AND status = 'approved' AND end_time > now() AND participant_count > 0 RETURNING id",
        user
    )
    .fetch_all(&mut *change)
    .await?;
    let mut saved = Vec::new();
    for event in cancelled {
        saved.push(activity::save_about_event(&mut change, Kind::EventCancelled, event).await?);
    }
    let ended = sqlx::query_scalar!("DELETE FROM sessions WHERE user_id = $1 RETURNING id", user)
        .fetch_all(&mut *change)
        .await?;
    email.await?;
    change.commit().await?;
    session::forget(app, ended).await;
    forget(app, user).await;
    for notices in saved {
        notices.announce(app).await;
    }
    // Again: somebody can sign in up to the moment it is hidden.
    let _ = session::end_all(app, user, "").await;
    Ok(())
}

/// Picks the longest member where this person is the only admin that others can reach. Someone who is
/// leaving too is picked only when nobody else is there.
pub(super) async fn give_communities_an_admin(db: &mut PgConnection, user: i64) -> Result<()> {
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
