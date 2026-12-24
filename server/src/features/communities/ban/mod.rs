use super::{
    community::{changed_for, lock, require_admin},
    member::{find_member, remove_member},
    person::{Listed, Person, person},
};
use crate::{
    app::App,
    features::people::{self, paging::PageCursor},
    platform::{
        error::{Result, invalid, not_found},
        http::{Json as Body, Me, Path, Query, done},
        text,
    },
};
use axum::{Json, extract::State};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const REASON_MOST: usize = 200;

#[derive(Serialize)]
pub(super) struct Banned {
    #[serde(flatten)]
    person: Person,
    reason: String,
    created_at: String,
    /// 0 when that admin deleted their account.
    banned_by: i64,
    banned_name: String,
}

pub(super) async fn bans(
    State(app): State<App>,
    me: Me,
    Path(id): Path<i64>,
    Query(at): Query<PageCursor>,
) -> Result<Json<Listed<Banned>>> {
    require_admin(&mut *app.write.acquire().await?, id, me.id).await?;
    let found = sqlx::query!(
        "SELECT b.user_id, b.reason, b.created_at, b.banned_by
        FROM community_bans b JOIN users u ON u.user_id = b.user_id AND u.delete_after IS NULL
        WHERE b.community_id = $1 ORDER BY b.created_at DESC, b.user_id LIMIT $2 OFFSET $3",
        id,
        at.limit(),
        at.offset()
    )
    .fetch_all(&app.read)
    .await?;
    let ids: Vec<i64> = found.iter().flat_map(|row| [Some(row.user_id), row.banned_by]).flatten().collect();
    let people = people::load(&app, &ids).await?;
    let meta = at.next(found.len());
    let data = found.into_iter().map(|row| Banned {
        person: person(&app, &people, row.user_id),
        reason: row.reason,
        created_at: text::time(row.created_at),
        banned_by: row.banned_by.unwrap_or(0),
        banned_name: row.banned_by.and_then(|by| people.get(&by)).map(|by| by.username.clone()).unwrap_or_default(),
    });
    Ok(Json(Listed { data: data.collect(), meta }))
}

#[derive(Deserialize)]
pub(super) struct Why {
    #[serde(default)]
    reason: String,
}

pub(super) async fn ban(
    State(app): State<App>,
    me: Me,
    Path((id, user)): Path<(i64, i64)>,
    Body(why): Body<Why>,
) -> Result<Json<Value>> {
    let reason = why.reason.trim();
    let mut change = app.write.begin().await?;
    lock(&mut change, id).await?;
    require_admin(&mut change, id, me.id).await?;
    if text::length(reason) > REASON_MOST {
        return Err(invalid("reason_too_long", "reason is too long"));
    }
    if find_member(&mut change, id, user).await?.is_some_and(|member| member.admin) {
        return Err(invalid("remove_admin_first", "take the admin role first"));
    }
    let there = sqlx::query_scalar!(r#"SELECT EXISTS (SELECT 1 FROM users WHERE user_id = $1) AS "there!""#, user)
        .fetch_one(&mut *change)
        .await?;
    if !there {
        return Err(people::user_not_found());
    }
    remove_member(&mut change, id, user).await?;
    sqlx::query!("DELETE FROM community_requests WHERE community_id = $1 AND user_id = $2", id, user)
        .execute(&mut *change)
        .await?;
    sqlx::query!(
        "DELETE FROM community_event_invitees i USING community_events e
        WHERE e.id = i.community_event_id AND e.community_id = $1 AND i.user_id = $2",
        id,
        user
    )
    .execute(&mut *change)
    .await?;
    // When two admins ban one after the other, the first ban stays.
    sqlx::query!(
        "INSERT INTO community_bans (community_id, user_id, banned_by, reason) VALUES ($1, $2, $3, $4)
        ON CONFLICT DO NOTHING",
        id,
        user,
        me.id,
        reason
    )
    .execute(&mut *change)
    .await?;
    change.commit().await?;
    changed_for(&app, user).await;
    done("person banned successfully")
}

pub(super) async fn lift_ban(
    State(app): State<App>,
    me: Me,
    Path((id, user)): Path<(i64, i64)>,
) -> Result<Json<Value>> {
    require_admin(&mut *app.write.acquire().await?, id, me.id).await?;
    let lifted = sqlx::query!("DELETE FROM community_bans WHERE community_id = $1 AND user_id = $2", id, user)
        .execute(&app.write)
        .await?;
    if lifted.rows_affected() == 0 {
        return Err(not_found("ban_not_found", "ban not found"));
    }
    changed_for(&app, user).await;
    done("ban lifted successfully")
}
