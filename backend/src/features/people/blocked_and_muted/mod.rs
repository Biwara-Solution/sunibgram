use super::{
    paging::{NextPage, PageCursor},
    person::{PersonView, views},
    privacy::stays,
};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Query},
    },
};
use axum::{Json, extract::State};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct MyPeople {
    data: Vec<PersonView>,
    meta: NextPage,
}

pub(super) async fn blocked(State(app): State<App>, me: Me, Query(at): Query<PageCursor>) -> Result<Json<MyPeople>> {
    my_people(&app, me.id, at, "user_blocks", "blocker_id", "blocked_id").await
}

pub(super) async fn muted(State(app): State<App>, me: Me, Query(at): Query<PageCursor>) -> Result<Json<MyPeople>> {
    my_people(&app, me.id, at, "user_mutes", "user_id", "muted_user_id").await
}

async fn my_people(app: &App, me: i64, at: PageCursor, table: &str, mine: &str, other: &str) -> Result<Json<MyPeople>> {
    let list = format!(
        "SELECT t.{other} FROM {table} t WHERE t.{mine} = $1 AND {}
        ORDER BY t.created_at DESC, t.{other} LIMIT $2 OFFSET $3",
        stays(&format!("t.{other}"))
    );
    let ids: Vec<i64> = sqlx::query_scalar(sqlx::AssertSqlSafe(list))
        .bind(me)
        .bind(at.limit())
        .bind(at.offset())
        .fetch_all(&app.read)
        .await?;
    Ok(Json(MyPeople { data: views(app, &ids).await?, meta: at.next(ids.len()) }))
}
