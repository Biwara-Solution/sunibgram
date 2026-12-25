use crate::{
    app::App,
    platform::{
        cache::USUAL,
        error::{Error, Result},
        http::Query,
    },
};
use axum::{Json, extract::State};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const CAMPUSES: &str = "campuses";

#[derive(Serialize, Deserialize)]
struct Campus {
    id: i64,
    name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    address: String,
    region: String,
    is_all_regions: bool,
}

#[derive(Deserialize)]
pub(super) struct Which {
    #[serde(default)]
    include_all: String,
}

/// "All regions" is only for events, so the sign-up page does not ask for it.
pub(super) async fn campuses(State(app): State<App>, Query(which): Query<Which>) -> Result<Json<Value>> {
    let mut all: Vec<Campus> = app
        .cache
        .or_read(CAMPUSES, USUAL, async || {
            let rows = sqlx::query_as!(
                Campus,
                "SELECT id, name, address, region, is_all_regions FROM faculty_locations
                ORDER BY sort_order, region, name"
            )
            .fetch_all(&app.read)
            .await?;
            Ok::<_, Error>(rows)
        })
        .await?;
    if which.include_all != "true" {
        all.retain(|campus| !campus.is_all_regions);
    }
    Ok(Json(json!({ "data": all })))
}
