use super::community::{PRIVATE, PUBLIC};
use crate::{
    app::App,
    platform::{
        error::{Error, Result, invalid, refused_by},
        http::Form,
        text,
    },
};
use sqlx::PgConnection;
use std::collections::BTreeSet;
use uuid::Uuid;

const NAME_MOST: usize = 50;

const DESCRIPTION_MOST: usize = 2000;

pub(super) const RULES_MOST: usize = 10;

const RULE_MOST: usize = 500;

pub struct Fields {
    pub(super) name: String,
    pub(super) description: String,
    pub(super) category: Uuid,
    pub(super) visibility: &'static str,
}

pub(super) fn read_fields(form: &Form) -> Result<Fields> {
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
pub(super) fn read_rules(sent: &[String]) -> Result<Vec<String>> {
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

pub(super) fn too_many_rules() -> Error {
    invalid("too_many_rules", "maximum 10 rules allowed")
}

/// The ids of the rules that stay, in their new order, each once. Sent as several fields or with commas.
pub(super) fn read_kept(sent: &[String]) -> Result<Vec<i64>> {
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

pub(super) async fn check_name_and_category(app: &App, fields: &Fields, own: Option<i64>) -> Result<()> {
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
pub(super) fn saving_failed(error: sqlx::Error) -> Error {
    if refused_by(&error) == Some("uq_communities_name") { name_taken() } else { error.into() }
}

pub(super) async fn add_rules(change: &mut PgConnection, community: i64, after: usize, rules: &[String]) -> Result<()> {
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
