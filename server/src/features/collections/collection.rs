use crate::{
    app::App,
    platform::{
        error::{Error, Result, forbidden, invalid, not_found, refused_by},
        text,
    },
};
use serde::{Deserialize, Serialize};

pub(super) const MOST: i64 = 50;

const NAME_MOST: usize = 50;

const DESCRIPTION_MOST: usize = 200;

#[derive(Deserialize)]
pub(super) struct Sent {
    #[serde(default)]
    pub(super) name: String,
    pub(super) description: Option<String>,
}

impl Sent {
    /// The name without the spaces around it.
    pub(super) fn checked(&self) -> Result<&str> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err(invalid("name_required", "name is required"));
        }
        if text::length(name) > NAME_MOST {
            return Err(invalid("name_too_long", "name too long"));
        }
        if self.description.as_deref().is_some_and(|words| text::length(words) > DESCRIPTION_MOST) {
            return Err(invalid("description_too_long", "description too long"));
        }
        Ok(name)
    }
}

pub(super) fn collection_not_found() -> Error {
    not_found("collection_not_found", "collection not found")
}

pub(super) fn name_refused(error: sqlx::Error) -> Error {
    match refused_by(&error) {
        Some("bookmark_collections_user_id_name_key") => {
            invalid("collection_name_taken", "collection name already exists")
        }
        _ => error.into(),
    }
}

pub(super) async fn own(app: &App, me: i64, id: i64) -> Result<()> {
    let owner = sqlx::query_scalar!("SELECT user_id FROM bookmark_collections WHERE id = $1", id)
        .fetch_optional(&app.write)
        .await?
        .ok_or_else(collection_not_found)?;
    if owner != me {
        return Err(forbidden("not_your_collection", "forbidden"));
    }
    Ok(())
}

#[derive(Serialize)]
pub(super) struct Collection {
    pub(super) id: i64,
    pub(super) name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) description: Option<String>,
    pub(super) item_count: i64,
    /// For the post that the list was asked about.
    pub(super) has_post: bool,
}

/// The collections of a person, newest first, or with `only` that one.
pub(super) async fn read(app: &App, me: i64, post: i64, only: Option<i64>) -> Result<Vec<Collection>> {
    Ok(sqlx::query_as!(
        Collection,
        r#"SELECT c.id, c.name, NULLIF(c.description, '') AS description,
            (SELECT count(*) FROM bookmark_collection_items i WHERE i.collection_id = c.id) AS "item_count!",
            EXISTS (SELECT 1 FROM bookmark_collection_items i
                WHERE i.collection_id = c.id AND i.thread_id = $2) AS "has_post!"
        FROM bookmark_collections c WHERE c.user_id = $1 AND ($3::bigint IS NULL OR c.id = $3)
        ORDER BY c.created_at DESC, c.id DESC LIMIT $4"#,
        me,
        post,
        only,
        MOST
    )
    .fetch_all(&app.write)
    .await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_collection_needs_a_short_name() {
        let sent = |name: &str, words: usize| Sent { name: name.into(), description: Some("a".repeat(words)) };
        assert_eq!(sent(" Study ", 200).checked().unwrap(), "Study");
        assert!(sent(" ", 0).checked().is_err() && sent(&"a".repeat(51), 0).checked().is_err());
        assert!(sent("Study", 201).checked().is_err());
    }
}
