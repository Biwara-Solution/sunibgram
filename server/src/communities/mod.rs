//! Communities: making and changing them, who is in them, and their posts.

use std::collections::BTreeSet;

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    app::App,
    core::{
        error::{Error, Result, forbidden, invalid, not_found, refused_by},
        files::{Place, check_image},
        http::{Form, Me, Path},
        text,
    },
    people::follows::found_by,
    posts,
};

mod members;
mod threads;

const NAME_MOST: usize = 50;
const DESCRIPTION_MOST: usize = 2000;
const RULES_MOST: usize = 10;
const RULE_MOST: usize = 500;
const PUBLIC: &str = "PUBLIC";
const PRIVATE: &str = "PRIVATE";

pub fn routes(app: &App) -> Router<App> {
    Router::new()
        .route("/communities", post(create))
        .route("/communities/{id}", get(one).put(update).delete(delete))
        .merge(members::routes())
        .merge(threads::routes(app))
}

pub fn community_not_found() -> Error {
    not_found("community_not_found", "community not found")
}

/// Locks a community until the change ends, so joining, banning and changing roles happen one after the
/// other. Posts can still be written meanwhile. It says whether the community is public.
pub async fn lock(change: &mut PgConnection, community: i64) -> Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT visibility = 'PUBLIC' AS "public!" FROM communities WHERE community_id = $1 FOR NO KEY UPDATE"#,
        community
    )
    .fetch_optional(change)
    .await?
    .ok_or_else(community_not_found)
}

/// Refuses everyone but the admins of the community.
pub async fn require_admin(db: &mut PgConnection, community: i64, user: i64) -> Result<()> {
    let admin = sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM community_members m
            WHERE m.community_id = c.community_id AND m.user_id = $2 AND m.role = 'ADMIN') AS "admin!"
        FROM communities c WHERE c.community_id = $1"#,
        community,
        user
    )
    .fetch_optional(db)
    .await?;
    match admin {
        Some(true) => Ok(()),
        Some(false) => Err(forbidden("community_admins_only", "forbidden")),
        None => Err(community_not_found()),
    }
}

/// Drops the cached search pages of one person, which say where they are a member.
async fn changed_for(app: &App, user: i64) {
    app.cache.forget_tags(&[found_by(user)]).await;
}

// Rules -----------------------------------------------------------------------------------------

struct Fields {
    name: String,
    description: String,
    category: Uuid,
    visibility: &'static str,
}

fn read_fields(form: &Form) -> Result<Fields> {
    let name = form.text("name").trim();
    if name.is_empty() {
        return Err(invalid("name_required", "name is required"));
    }
    if text::length(name) > NAME_MOST {
        return Err(invalid("name_too_long", "name must be 50 characters or less"));
    }
    let description = form.text("description").trim();
    if text::length(description) > DESCRIPTION_MOST {
        return Err(invalid("description_too_long", "description must be 2000 characters or less"));
    }
    let category = match form.text("category_id") {
        "" => return Err(invalid("category_required", "category is required")),
        id => id.parse::<Uuid>().map_err(|_| invalid("bad_request", "invalid category id"))?,
    };
    if category.is_nil() {
        return Err(invalid("category_required", "category is required"));
    }
    let visibility = if form.text("visibility") == PRIVATE { PRIVATE } else { PUBLIC };
    Ok(Fields { name: name.to_owned(), description: description.to_owned(), category, visibility })
}

/// The rules that have words, without spaces around them.
fn read_rules(sent: &[String]) -> Result<Vec<String>> {
    let rules: Vec<String> =
        sent.iter().map(|rule| rule.trim()).filter(|rule| !rule.is_empty()).map(str::to_owned).collect();
    if rules.iter().any(|rule| text::length(rule) > RULE_MOST) {
        return Err(invalid("rule_too_long", "each rule must be 500 characters or less"));
    }
    if rules.len() > RULES_MOST {
        return Err(too_many_rules());
    }
    Ok(rules)
}

fn too_many_rules() -> Error {
    invalid("too_many_rules", "maximum 10 rules allowed")
}

/// The ids of the rules that stay, in their new order, each once. Sent as several fields or with commas.
fn read_kept(sent: &[String]) -> Result<Vec<i64>> {
    let mut seen = BTreeSet::new();
    let mut kept = Vec::new();
    for id in sent.iter().flat_map(|ids| ids.split(',')).map(str::trim).filter(|id| !id.is_empty()) {
        let id = id.parse::<i64>().ok().filter(|id| *id > 0);
        let id = id.ok_or_else(|| invalid("bad_request", "invalid keep_rule_ids"))?;
        if seen.insert(id) {
            kept.push(id);
        }
    }
    Ok(kept)
}

async fn check_name_and_category(app: &App, fields: &Fields, own: Option<i64>) -> Result<()> {
    let found = sqlx::query!(
        r#"SELECT EXISTS (SELECT 1 FROM communities
                WHERE lower(name) = lower($1) AND community_id IS DISTINCT FROM $2) AS "taken!",
            EXISTS (SELECT 1 FROM categories WHERE id = $3) AS "category!""#,
        fields.name,
        own,
        fields.category
    )
    .fetch_one(&app.write)
    .await?;
    if found.taken {
        return Err(name_taken());
    }
    if !found.category {
        return Err(invalid("category_not_found", "category not found"));
    }
    Ok(())
}

fn name_taken() -> Error {
    invalid("community_name_taken", "community name already taken")
}

/// Two people can choose one name at the same moment.
fn saving_failed(error: sqlx::Error) -> Error {
    if refused_by(&error) == Some("uq_communities_name") { name_taken() } else { error.into() }
}

async fn add_rules(change: &mut PgConnection, community: i64, after: usize, rules: &[String]) -> Result<()> {
    sqlx::query!(
        "INSERT INTO community_rules (community_id, order_num, text)
        SELECT $1, $2 + rule.place, rule.text FROM unnest($3::text[]) WITH ORDINALITY AS rule (text, place)",
        community,
        after as i64,
        rules
    )
    .execute(change)
    .await?;
    Ok(())
}

// Making and changing ---------------------------------------------------------------------------

async fn create(State(app): State<App>, me: Me, form: Form) -> Result<(StatusCode, Json<Value>)> {
    let fields = read_fields(&form)?;
    let rules = read_rules(form.texts("rules"))?;
    let banner = form.file("banner");
    banner.map(check_image).transpose()?;
    check_name_and_category(&app, &fields, None).await?;
    let banner = match banner {
        Some(file) => app.files.store(Place::CommunityBanner, file).await?,
        None => String::new(),
    };
    let saving = async {
        let mut change = app.write.begin().await?;
        let id = sqlx::query_scalar!(
            "INSERT INTO communities (user_id, name, description, category_id, visibility, banner_object_name)
            VALUES ($1, $2, $3, $4, $5, $6) RETURNING community_id",
            me.id,
            fields.name,
            fields.description,
            fields.category,
            fields.visibility,
            banner
        )
        .fetch_one(&mut *change)
        .await
        .map_err(saving_failed)?;
        sqlx::query!(
            "INSERT INTO community_members (community_id, user_id, role, admin_since) VALUES ($1, $2, 'ADMIN', now())",
            id,
            me.id
        )
        .execute(&mut *change)
        .await?;
        add_rules(&mut change, id, 0, &rules).await?;
        change.commit().await?;
        Ok::<i64, Error>(id)
    };
    let id = match saving.await {
        Ok(id) => id,
        Err(error) => {
            if !banner.is_empty() {
                app.files.drop(&[banner]).await;
            }
            return Err(error);
        }
    };
    changed_for(&app, me.id).await;
    Ok((StatusCode::CREATED, Json(json!({ "message": "community created successfully", "community_id": id }))))
}

async fn update(State(app): State<App>, me: Me, Path(id): Path<i64>, form: Form) -> Result<Json<Value>> {
    require_admin(&mut *app.write.acquire().await?, id, me.id).await?;
    let fields = read_fields(&form)?;
    let kept = read_kept(form.texts("keep_rule_ids"))?;
    let rules = read_rules(form.texts("new_rules"))?;
    if kept.len() + rules.len() > RULES_MOST {
        return Err(too_many_rules());
    }
    let clear = form.text("clear_banner") == "true";
    let banner = form.file("banner");
    if clear && banner.is_some() {
        return Err(invalid("bad_request", "cannot upload banner and clear_banner simultaneously"));
    }
    banner.map(check_image).transpose()?;
    check_name_and_category(&app, &fields, Some(id)).await?;
    let banner = match banner {
        Some(file) => Some(app.files.store(Place::CommunityBanner, file).await?),
        None => None,
    };
    let confirmed = form.text("confirm_public") == "true";
    let saving = async {
        let mut change = app.write.begin().await?;
        let public = lock(&mut change, id).await?;
        require_admin(&mut change, id, me.id).await?;
        if !public && fields.visibility == PUBLIC && !confirmed {
            return Err(invalid("confirm_public", "confirm that everybody can read the old posts too"));
        }
        sqlx::query!(
            "UPDATE communities SET name = $2, description = $3, category_id = $4, visibility = $5,
                banner_object_name = COALESCE($6, banner_object_name), updated_at = now()
            WHERE community_id = $1",
            id,
            fields.name,
            fields.description,
            fields.category,
            fields.visibility,
            banner.as_deref().or(clear.then_some(""))
        )
        .execute(&mut *change)
        .await
        .map_err(saving_failed)?;
        sqlx::query!("DELETE FROM community_rules WHERE community_id = $1 AND id <> ALL($2)", id, &kept)
            .execute(&mut *change)
            .await?;
        // One statement, because the numbers are only checked when it ends.
        let ordered = sqlx::query!(
            "UPDATE community_rules r SET order_num = kept.place, updated_at = now()
            FROM unnest($2::bigint[]) WITH ORDINALITY AS kept (id, place)
            WHERE r.id = kept.id AND r.community_id = $1",
            id,
            &kept
        )
        .execute(&mut *change)
        .await?;
        if ordered.rows_affected() != kept.len() as u64 {
            return Err(invalid("bad_rules", "one or more keep_rule_ids do not belong to community"));
        }
        add_rules(&mut change, id, kept.len(), &rules).await?;
        change.commit().await?;
        Ok::<(), Error>(())
    };
    if let Err(error) = saving.await {
        if let Some(banner) = banner {
            app.files.drop(&[banner]).await;
        }
        return Err(error);
    }
    posts::forget(&app, &posts::newest_in_community(&app, id).await?).await;
    changed_for(&app, me.id).await;
    Ok(Json(json!({ "message": "community updated successfully" })))
}

/// The members, events and posts go with the community, through the links of the tables.
async fn delete(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Value>> {
    require_admin(&mut *app.write.acquire().await?, id, me.id).await?;
    let newest = posts::newest_in_community(&app, id).await?;
    let mut change = app.write.begin().await?;
    lock(&mut change, id).await?;
    require_admin(&mut change, id, me.id).await?;
    sqlx::query!(
        "WITH gone AS (DELETE FROM communities WHERE community_id = $1 RETURNING name)
        INSERT INTO deletions (kind, name, actor_user_id) SELECT 'community', name, $2 FROM gone",
        id,
        me.id
    )
    .execute(&mut *change)
    .await?;
    change.commit().await?;
    posts::forget(&app, &newest).await;
    changed_for(&app, me.id).await;
    Ok(Json(json!({ "message": "community deleted successfully" })))
}

// Reading ---------------------------------------------------------------------------------------

#[derive(Serialize)]
struct Rule {
    id: i64,
    text: String,
}

#[derive(Serialize)]
struct Community {
    community_id: i64,
    name: String,
    description: String,
    rules: Vec<Rule>,
    category_id: String,
    category_name: String,
    visibility: String,
    banner_url: String,
    member_count: i32,
    /// ADMIN or MEMBER, and empty when the viewer is not a member.
    role: String,
    is_requested: bool,
    is_banned: bool,
}

async fn one(State(app): State<App>, me: Me, Path(id): Path<i64>) -> Result<Json<Community>> {
    let found = sqlx::query!(
        r#"SELECT c.name, c.description, c.category_id, cat.name AS "category_name?", c.visibility,
            c.banner_object_name, c.member_count, m.role AS "role?",
            m.user_id IS NULL AND EXISTS (SELECT 1 FROM community_bans b
                WHERE b.community_id = c.community_id AND b.user_id = $2) AS "banned!",
            m.user_id IS NULL AND EXISTS (SELECT 1 FROM community_requests q
                WHERE q.community_id = c.community_id AND q.user_id = $2 AND q.status = 'PENDING') AS "requested!"
        FROM communities c
        LEFT JOIN categories cat ON cat.id = c.category_id
        LEFT JOIN community_members m ON m.community_id = c.community_id AND m.user_id = $2
        WHERE c.community_id = $1"#,
        id,
        me.id
    )
    .fetch_optional(&app.read)
    .await?
    .ok_or_else(community_not_found)?;
    let rules =
        sqlx::query_as!(Rule, "SELECT id, text FROM community_rules WHERE community_id = $1 ORDER BY order_num", id)
            .fetch_all(&app.read)
            .await?;
    Ok(Json(Community {
        community_id: id,
        name: found.name,
        description: found.description,
        rules,
        category_id: found.category_id.map(|id| id.to_string()).unwrap_or_default(),
        category_name: found.category_name.unwrap_or_default(),
        visibility: found.visibility,
        banner_url: app.files.url(&found.banner_object_name),
        member_count: found.member_count,
        role: found.role.unwrap_or_default(),
        is_requested: found.requested && !found.banned,
        is_banned: found.banned,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(sent: &[&str]) -> Vec<String> {
        sent.iter().map(|word| (*word).to_owned()).collect()
    }

    #[test]
    fn empty_rules_do_not_count() {
        assert_eq!(read_rules(&words(&[" Be kind ", "  "])).unwrap(), ["Be kind"]);
        assert_eq!(read_rules(&words(&["a"; 11])).unwrap_err().code, "too_many_rules");
        assert_eq!(read_rules(&words(&[&"a".repeat(501)])).unwrap_err().code, "rule_too_long");
    }

    #[test]
    fn kept_rules_keep_their_order() {
        assert_eq!(read_kept(&words(&["3, 1", "3", ""])).unwrap(), [3, 1]);
        assert!(read_kept(&words(&["0"])).is_err());
        assert!(read_kept(&words(&["x"])).is_err());
    }
}
