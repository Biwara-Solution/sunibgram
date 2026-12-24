use super::feed::MOST;
use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::{Json as Body, Me, done},
    },
};
use axum::{Json, extract::State};
use serde::Deserialize;
use serde_json::{Value, json};

/// Every feed a student can have, plus Following and My faculty.
const ORDER_MOST: usize = 2 * MOST as usize + 2;

#[derive(Deserialize)]
pub(super) struct Order {
    order: Vec<String>,
}

fn check_order(order: &[String]) -> Result<()> {
    if order.len() > ORDER_MOST {
        return Err(invalid("too_many_feeds", "too many feeds"));
    }
    if order.iter().any(|key| key.len() > 20) {
        return Err(invalid("bad_request", "invalid feed"));
    }
    Ok(())
}

pub(super) async fn set_order(State(app): State<App>, me: Me, Body(sent): Body<Order>) -> Result<Json<Value>> {
    check_order(&sent.order)?;
    sqlx::query!("UPDATE user_settings SET feed_order = $2 WHERE user_id = $1", me.id, json!(sent.order))
        .execute(&app.write)
        .await?;
    done("order saved successfully")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::feeds::feed::Sent;

    fn sent(name: &str, topics: &[&str], people: &[i64]) -> Sent {
        let topics = topics.iter().map(|topic| topic.to_string()).collect();
        Sent { name: name.into(), topics, people: people.to_vec(), is_public: false }
    }

    #[test]
    fn a_feed_has_limits() {
        for (name, wrong) in [
            ("empty", sent("Empty", &["#"], &[])),
            ("no name", sent(" ", &["aa"], &[])),
            ("a long name", sent(&"a".repeat(41), &["aa"], &[])),
            ("a topic of one letter", sent("C", &["c"], &[])),
            ("six topics", sent("Six", &["aa", "bb", "cc", "dd", "ee", "ff"], &[])),
            ("51 people", sent("All", &[], &(1..=51).collect::<Vec<_>>())),
        ] {
            assert!(wrong.clean().is_err(), "{name}");
        }
        assert!(check_order(&vec!["1".to_owned(); ORDER_MOST]).is_ok());
        assert!(check_order(&vec!["1".to_owned(); ORDER_MOST + 1]).is_err());
        assert!(check_order(&["a".repeat(21)]).is_err());
    }
}
