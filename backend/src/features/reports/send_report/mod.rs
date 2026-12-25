use super::report::{EXPLANATION_MOST, refused};
use crate::{
    app::App,
    features::people::person::user_not_found,
    platform::{
        error::{Result, invalid, not_found},
        http::{Json as Body, Me},
        text,
    },
};
use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

enum About {
    Person(i64),
    Post(i64),
}

#[derive(Deserialize)]
pub(super) struct NewReport {
    reported_user_id: Option<i64>,
    reported_post_id: Option<i64>,
    #[serde(default)]
    violation_id: String,
    #[serde(default)]
    explanation: String,
}

impl NewReport {
    fn checked(&self, me: i64) -> Result<(About, Uuid, &str)> {
        let violation = self.violation_id.parse().map_err(|_| invalid("bad_request", "invalid violation id"))?;
        let explanation = self.explanation.trim();
        if text::length(explanation) > EXPLANATION_MOST {
            return Err(invalid("explanation_too_long", "explanation must be 2000 characters or less"));
        }
        let about = match (self.reported_user_id, self.reported_post_id) {
            (Some(user), None) if user == me => {
                return Err(invalid("report_self", "you cannot report yourself"));
            }
            (Some(user), None) => About::Person(user),
            (None, Some(post)) => About::Post(post),
            _ => return Err(invalid("bad_request", "exactly one reported_user_id or reported_post_id is required")),
        };
        Ok((about, violation, explanation))
    }
}

/// A second report about the same thing is accepted and not saved while the first one is open.
pub(super) async fn report(
    State(app): State<App>,
    me: Me,
    Body(sent): Body<NewReport>,
) -> Result<(StatusCode, Json<Value>)> {
    let (about, violation, explanation) = sent.checked(me.id)?;
    match about {
        About::Post(post) => {
            let there = sqlx::query_scalar!(
                r#"SELECT EXISTS (SELECT 1 FROM threads t JOIN users u ON u.user_id = t.user_id
                    WHERE t.thread_id = $1 AND u.delete_after IS NULL) AS "there!""#,
                post
            )
            .fetch_one(&app.write)
            .await?;
            if !there {
                return Err(not_found("post_not_found", "reported post not found"));
            }
            sqlx::query!(
                "INSERT INTO reports (reporter_id, about, reported_user_id, reported_post_id, post_text,
                    violation_id, explanation)
                SELECT $1, CASE WHEN parent_id IS NULL THEN 'post' ELSE 'reply' END, user_id, thread_id, content, $2, $3
                FROM threads WHERE thread_id = $4
                ON CONFLICT DO NOTHING",
                me.id,
                violation,
                explanation,
                post
            )
            .execute(&app.write)
            .await
            .map_err(refused)?;
        }
        About::Person(user) => {
            let there = sqlx::query_scalar!(
                r#"SELECT EXISTS (SELECT 1 FROM users WHERE user_id = $1 AND delete_after IS NULL) AS "there!""#,
                user
            )
            .fetch_one(&app.write)
            .await?;
            if !there {
                return Err(user_not_found());
            }
            sqlx::query!(
                "INSERT INTO reports (reporter_id, about, reported_user_id, violation_id, explanation)
                VALUES ($1, 'person', $2, $3, $4)
                ON CONFLICT DO NOTHING",
                me.id,
                user,
                violation,
                explanation
            )
            .execute(&app.write)
            .await
            .map_err(refused)?;
        }
    }
    Ok((StatusCode::CREATED, Json(json!({ "message": "report submitted successfully" }))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::reports::report::check_status;

    #[test]
    fn a_report_is_about_one_thing() {
        let report = |user, post, explanation: &str| NewReport {
            reported_user_id: user,
            reported_post_id: post,
            violation_id: Uuid::nil().to_string(),
            explanation: explanation.into(),
        };
        assert!(report(Some(2), None, " rude ").checked(1).is_ok_and(|(_, _, text)| text == "rude"));
        assert!(report(None, Some(5), "").checked(1).is_ok());
        for (name, wrong) in [
            ("nothing", report(None, None, "")),
            ("both", report(Some(2), Some(5), "")),
            ("yourself", report(Some(1), None, "")),
            ("too long", report(Some(2), None, &"a".repeat(2001))),
        ] {
            assert!(wrong.checked(1).is_err(), "{name}");
        }
        assert!(check_status("resolved").is_ok() && check_status("done").is_err());
    }
}
