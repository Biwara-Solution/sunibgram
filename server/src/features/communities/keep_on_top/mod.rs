use super::{
    community::{changed_for, community_not_found},
    pin_post::PINS_MOST,
};
use crate::{
    app::App,
    platform::{
        error::{Result, invalid},
        http::{Me, Path, done},
    },
};
use axum::{Json, extract::State};
use serde_json::Value;

pub(super) async fn keep_on_top(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let mut change = app.write.begin().await?;
    // Two pins of one person wait for each other, so there are never more than the most.
    sqlx::query!("SELECT pg_advisory_xact_lock(hashtextextended('community_pins', $1))", me.id)
        .execute(&mut *change)
        .await?;
    let found = sqlx::query!(
        r#"SELECT c.visibility = 'PUBLIC' OR EXISTS (SELECT 1 FROM community_members m
                WHERE m.community_id = c.community_id AND m.user_id = $2) AS "open!",
            EXISTS (SELECT 1 FROM user_community_pins p
                WHERE p.community_id = c.community_id AND p.user_id = $2) AS "pinned!",
            (SELECT count(*) FROM user_community_pins p WHERE p.user_id = $2) AS "pins!"
        FROM communities c WHERE c.community_id = $1"#,
        id,
        me.id
    )
    .fetch_optional(&mut *change)
    .await?
    .ok_or_else(community_not_found)?;
    if !found.open {
        return Err(invalid("members_only", "you must be a member to pin this community"));
    }
    if found.pinned {
        return Err(invalid("already_pinned", "already pinned"));
    }
    if found.pins >= PINS_MOST {
        return Err(invalid("too_many_pins", "maximum of 3 pinned communities reached"));
    }
    sqlx::query!("INSERT INTO user_community_pins (user_id, community_id) VALUES ($1, $2)", me.id, id)
        .execute(&mut *change)
        .await?;
    change.commit().await?;
    changed_for(&app, me.id).await;
    done("community pinned successfully")
}

pub(super) async fn take_off_top(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    let ended = sqlx::query!("DELETE FROM user_community_pins WHERE user_id = $1 AND community_id = $2", me.id, id)
        .execute(&app.write)
        .await?;
    if ended.rows_affected() == 0 {
        return Err(invalid("not_pinned", "not pinned"));
    }
    changed_for(&app, me.id).await;
    done("community unpinned successfully")
}
