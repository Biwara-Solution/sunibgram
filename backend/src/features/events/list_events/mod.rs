use super::event::{EVENTS, Found, Item, item, open_to_viewer};
use crate::{
    app::App,
    features::people::paging::{NextPage, PageCursor},
    platform::{
        db::{for_viewer, like},
        error::{Result, invalid},
        http::{Me, Query},
    },
};
use axum::{Json, extract::State};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub(super) struct Which {
    #[serde(default)]
    when: String,
    #[serde(default)]
    q: String,
    campus: Option<String>,
    #[serde(default)]
    show: String,
}

#[derive(Serialize)]
pub(super) struct Events {
    data: Vec<Item>,
    meta: NextPage,
}

/// What `when` adds to the list, and its order. Without one, what is not over comes first, soonest on top,
/// then what is over, newest on top.
fn when(when: &str) -> Result<(&'static str, &'static str)> {
    Ok(match when {
        "upcoming" => (" AND events.start_time > now()", "events.start_time, events.id"),
        "now" => (" AND events.start_time <= now() AND events.end_time >= now()", "events.start_time, events.id"),
        "past" => (" AND events.end_time < now()", "events.end_time DESC, events.id"),
        "" => (
            "",
            "events.end_time < now(), CASE WHEN events.end_time < now()
                THEN -extract(epoch FROM events.start_time) ELSE extract(epoch FROM events.start_time) END, events.id",
        ),
        _ => return Err(invalid("invalid_time", "invalid time: use upcoming, now or past")),
    })
}

/// Every list outside the admin pages: the calendar, search, my events and the events I go to.
pub(super) async fn all(
    State(app): State<App>,
    me: Me,
    Query(which): Query<Which>,
    Query(at): Query<PageCursor>,
) -> Result<Json<Events>> {
    let (time, order) = when(&which.when)?;
    let mut query = for_viewer(me.id, EVENTS);
    match which.show.as_str() {
        "mine" => {
            query.push(" AND events.user_id = $1 AND events.status <> 'cancelled'");
        }
        "joined" => {
            open_to_viewer(&mut query);
            query.push(" AND mine.user_id IS NOT NULL AND events.status IN ('approved', 'cancelled')");
        }
        _ => {
            open_to_viewer(&mut query);
            query.push(" AND events.status = 'approved'");
        }
    }
    query.push(time);
    let words = which.q.trim();
    if !words.is_empty() {
        let pattern = like(words);
        query.push(" AND (events.title ILIKE ").push_bind(pattern.clone());
        query.push(" OR events.location ILIKE ").push_bind(pattern.clone());
        query.push(" OR events.description ILIKE ").push_bind(pattern).push(")");
    }
    let campus = which.campus.and_then(|campus| campus.parse::<i64>().ok()).filter(|campus| *campus > 0);
    if let Some(campus) = campus {
        query.push(
            " AND EXISTS (SELECT 1 FROM event_faculty_locations a
                JOIN faculty_locations c ON c.id = a.faculty_location_id
                WHERE a.event_id = events.id AND (c.is_all_regions OR c.id = ",
        );
        query.push_bind(campus).push("))");
    }
    query.push(format!(" ORDER BY {order} LIMIT "));
    query.push_bind(at.limit()).push(" OFFSET ").push_bind(at.offset());
    let found: Vec<Found> = query.build_query_as().persistent(words.is_empty()).fetch_all(&app.read).await?;
    let meta = at.next(found.len());
    let data = found.into_iter().map(|found| {
        let counts = found.user_id == me.id;
        item(&app, found, counts)
    });
    Ok(Json(Events { data: data.collect(), meta }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_knows_three_times() {
        assert!(when("past").unwrap().1.starts_with("events.end_time DESC"));
        assert_eq!(when("").unwrap().0, "");
        assert_eq!(when("soon").unwrap_err().code, "invalid_time");
    }
}
