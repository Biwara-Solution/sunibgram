use super::event::{Item, find, item};
use crate::{
    app::App,
    platform::{
        error::Result,
        http::{Me, Path},
        text,
    },
};
use axum::{Json, extract::State};
use serde::Serialize;
use uuid::Uuid;

#[derive(Serialize)]
struct Document {
    name: String,
    url: String,
}

#[derive(Serialize)]
struct Note {
    revision_number: i64,
    notes: String,
    admin_name: String,
    created_at: String,
}

#[derive(Serialize)]
pub(super) struct Detail {
    #[serde(flatten)]
    item: Item,
    docs: Vec<Document>,
    #[serde(skip_serializing_if = "Option::is_none")]
    review_note: Option<String>,
    /// Only for admins.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<Note>,
}

pub(super) async fn one(State(app): State<App>, me: Me, Path(id): Path<Uuid>) -> Result<Json<Detail>> {
    let mut found = find(&app.read, me.id, me.is_admin(), id).await?;
    let mut docs = Vec::new();
    if !found.document_object_name.is_empty() {
        docs.push(Document {
            url: app.files.link(&found.document_object_name).await?,
            name: std::mem::take(&mut found.document_name),
        });
    }
    let notes = if me.is_admin() { notes(&app, id).await? } else { Vec::new() };
    let review_note = found.review_note.take().filter(|note| !note.is_empty());
    let counts = found.user_id == me.id;
    Ok(Json(Detail { item: item(&app, found, counts), docs, review_note, notes }))
}

async fn notes(app: &App, event: Uuid) -> Result<Vec<Note>> {
    let rows = sqlx::query!(
        r#"SELECT v.note, COALESCE(u.name, '') AS "admin!", v.created_at
        FROM event_reviews v LEFT JOIN users u ON u.user_id = v.admin_id
        WHERE v.event_id = $1 AND v.action IN ('declined', 'revision')
        ORDER BY v.created_at"#,
        event
    )
    .fetch_all(&app.read)
    .await?;
    Ok(rows
        .into_iter()
        .zip(1..)
        .map(|(row, revision_number)| Note {
            revision_number,
            notes: row.note,
            admin_name: row.admin,
            created_at: text::time(row.created_at),
        })
        .collect())
}
