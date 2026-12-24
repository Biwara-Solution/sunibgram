//! The Database page: every table with its columns, links and comment, as the database itself says.

use axum::{Json, Router, extract::State, routing::get};
use serde::Serialize;
use serde_json::{Value, json};

use crate::{app::App, core::error::Result};

pub fn routes() -> Router<App> {
    Router::new().route("/admin/schema", get(schema))
}

#[derive(Serialize)]
struct Table {
    name: String,
    about: String,
    columns: Vec<Column>,
    referenced_by: Vec<Reference>,
}

#[derive(Serialize)]
struct Column {
    name: String,
    #[serde(rename = "type")]
    kind: String,
    nullable: bool,
    is_pk: bool,
    is_unique: bool,
    is_fk: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    fk_table: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fk_column: Option<String>,
}

#[derive(Serialize)]
struct Reference {
    from_table: String,
    from_column: String,
    to_column: String,
}

struct Link {
    from_table: String,
    from_column: String,
    to_table: String,
    to_column: String,
}

async fn schema(State(app): State<App>) -> Result<Json<Value>> {
    let columns = sqlx::query!(
        r#"SELECT c.relname::text AS "table!", COALESCE(obj_description(c.oid, 'pg_class'), '') AS "about!",
            a.attname::text AS "name!", format_type(a.atttypid, NULL) AS "kind!", NOT a.attnotnull AS "nullable!",
            EXISTS (SELECT 1 FROM pg_constraint k
                WHERE k.conrelid = c.oid AND k.contype = 'p' AND a.attnum = ANY(k.conkey)) AS "is_pk!",
            EXISTS (SELECT 1 FROM pg_constraint k
                WHERE k.conrelid = c.oid AND k.contype = 'u' AND a.attnum = ANY(k.conkey)) AS "is_unique!"
        FROM pg_class c
        JOIN pg_attribute a ON a.attrelid = c.oid AND a.attnum > 0 AND NOT a.attisdropped
        WHERE c.relnamespace = 'public'::regnamespace AND c.relkind = 'r' AND c.relname <> '_sqlx_migrations'
        ORDER BY c.relname, a.attnum"#
    )
    .fetch_all(&app.read);
    let links = sqlx::query_as!(
        Link,
        r#"SELECT here.relname::text AS "from_table!", a.attname::text AS "from_column!",
            there.relname::text AS "to_table!", f.attname::text AS "to_column!"
        FROM pg_constraint k
        CROSS JOIN LATERAL unnest(k.conkey, k.confkey) AS pair (here, there)
        JOIN pg_class here ON here.oid = k.conrelid
        JOIN pg_class there ON there.oid = k.confrelid
        JOIN pg_attribute a ON a.attrelid = k.conrelid AND a.attnum = pair.here
        JOIN pg_attribute f ON f.attrelid = k.confrelid AND f.attnum = pair.there
        WHERE k.contype = 'f' AND k.connamespace = 'public'::regnamespace
        ORDER BY 1, 2, 3"#
    )
    .fetch_all(&app.read);
    let (columns, links) = tokio::try_join!(columns, links)?;

    let mut tables: Vec<Table> = Vec::new();
    for column in columns {
        if tables.last().is_none_or(|table| table.name != column.table) {
            let referenced_by = links
                .iter()
                .filter(|link| link.to_table == column.table)
                .map(|link| Reference {
                    from_table: link.from_table.clone(),
                    from_column: link.from_column.clone(),
                    to_column: link.to_column.clone(),
                })
                .collect();
            tables.push(Table { name: column.table.clone(), about: column.about, columns: Vec::new(), referenced_by });
        }
        let link = links.iter().rfind(|link| link.from_table == column.table && link.from_column == column.name);
        tables.last_mut().expect("added above").columns.push(Column {
            name: column.name,
            kind: column.kind,
            nullable: column.nullable,
            is_pk: column.is_pk,
            is_unique: column.is_unique,
            is_fk: link.is_some(),
            fk_table: link.map(|link| link.to_table.clone()),
            fk_column: link.map(|link| link.to_column.clone()),
        });
    }
    Ok(Json(json!({ "tables": tables })))
}
