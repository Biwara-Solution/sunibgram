use super::{
    community::{changed_for, lock, require_admin},
    member::{add_member, already_member, is_banned},
    person::{Person, person},
};
use crate::{
    app::App,
    features::{
        activity::{self, kind::Kind},
        people,
        posts::create_post::banned,
    },
    platform::{
        error::{Error, Result, not_found},
        http::{Me, Path, done},
        text,
    },
};
use axum::{Json, extract::State};
use serde::Serialize;
use serde_json::Value;

pub(super) fn request_not_found() -> Error {
    not_found("request_not_found", "request not found")
}

pub(super) async fn approve(State(app): State<App>, me: Me, Path((id, user)): Path<(i64, i64)>) -> Result<Json<Value>> {
    let mut change = app.write.begin().await?;
    lock(&mut change, id).await?;
    require_admin(&mut change, id, me.id).await?;
    let taken = sqlx::query!(
        "DELETE FROM community_requests WHERE community_id = $1 AND user_id = $2 AND status = 'PENDING'",
        id,
        user
    )
    .execute(&mut *change)
    .await?;
    if taken.rows_affected() == 0 {
        return Err(request_not_found());
    }
    if is_banned(&mut change, id, user).await? {
        return Err(banned());
    }
    if !add_member(&mut change, id, user).await? {
        return Err(already_member());
    }
    change.commit().await?;
    changed_for(&app, user).await;
    activity::tell(&app, Kind::CommunityAccepted, me.id, id, [user]);
    done("request approved")
}

pub(super) async fn decline(State(app): State<App>, me: Me, Path((id, user)): Path<(i64, i64)>) -> Result<Json<Value>> {
    require_admin(&mut *app.write.acquire().await?, id, me.id).await?;
    let declined = sqlx::query!(
        "UPDATE community_requests SET status = 'DECLINED', updated_at = now()
        WHERE community_id = $1 AND user_id = $2 AND status = 'PENDING'",
        id,
        user
    )
    .execute(&app.write)
    .await?;
    if declined.rows_affected() == 0 {
        return Err(request_not_found());
    }
    changed_for(&app, user).await;
    done("request declined")
}

#[derive(Serialize)]
struct Asking {
    #[serde(flatten)]
    person: Person,
    created_at: String,
}

#[derive(Serialize)]
pub(super) struct Requests {
    data: Vec<Asking>,
}

// shortcut: an admin sees the newest 100 requests, and the next ones after answering these. Page the list
// when communities get more than that at once.
pub(super) async fn requests(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Requests>> {
    require_admin(&mut *app.write.acquire().await?, id, me.id).await?;
    let found = sqlx::query!(
        "SELECT q.user_id, q.created_at
        FROM community_requests q JOIN users u ON u.user_id = q.user_id AND u.delete_after IS NULL
        WHERE q.community_id = $1 AND q.status = 'PENDING' ORDER BY q.created_at DESC, q.user_id LIMIT 100",
        id
    )
    .fetch_all(&app.read)
    .await?;
    let ids: Vec<i64> = found.iter().map(|row| row.user_id).collect();
    let people = people::load(&app, &ids).await?;
    let data = found
        .into_iter()
        .map(|row| Asking { person: person(&app, &people, row.user_id), created_at: text::time(row.created_at) });
    Ok(Json(Requests { data: data.collect() }))
}
