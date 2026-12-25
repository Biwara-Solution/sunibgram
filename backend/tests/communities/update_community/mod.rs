use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_name_is_taken_in_any_case(db: PgPool) {
    let site = Site::new(db).await;
    let (first, second) = (site.student("first").await, site.student("second").await);
    let chess = site.community(&first, "Chess", "PUBLIC").await;
    let other = site.community(&first, "Other", "PUBLIC").await;
    let category = category(&site).await;
    let picture = photo();
    let banner: [(&str, &str, &[u8]); 1] = [("banner", "banner.png", &picture)];

    let taken = [("name", "cHeSs"), ("category_id", category.as_str())];
    site.form(Method::POST, "/api/communities", Some(&second), &taken, &banner)
        .await
        .refused(400, "community_name_taken");
    let nowhere = [("name", "New"), ("category_id", "00000000-0000-4000-8000-000000000000")];
    site.form(Method::POST, "/api/communities", Some(&second), &nowhere, &banner)
        .await
        .refused(400, "category_not_found");
    edit(&site, other, &first, "CHESS", &[], &banner).await.refused(400, "community_name_taken");
    assert!(site.stored.names().is_empty(), "{:?}", site.stored.names());
    edit(&site, chess, &first, "CHESS", &[], &[]).await.ok();

    // At the same moment, only the one that is saved keeps its file.
    let fields = [("name", "Go"), ("category_id", category.as_str())];
    let make = |who| site.form(Method::POST, "/api/communities", Some(who), &fields, &banner);
    let (a, b) = tokio::join!(make(&first), make(&second));
    assert_ne!(a.status.is_success(), b.status.is_success(), "{} and {}", a.body, b.body);
    let lost = if a.status.is_success() { b } else { a };
    lost.refused(400, "community_name_taken");
    let kept: String = sqlx::query_scalar("SELECT banner_object_name FROM communities WHERE name = 'Go'")
        .fetch_one(site.db())
        .await
        .unwrap();
    let id = kept.split_once('/').unwrap().1.get(..36).unwrap();
    let stored = site.stored.names();
    assert!(!stored.is_empty() && stored.iter().all(|name| name.contains(id)), "{stored:?} for {kept}");
}

#[sqlx::test(migrations = "./migrations")]
async fn rules_are_kept_reordered_and_added_in_one_update(db: PgPool) {
    let site = Site::new(db).await;
    let owner = site.student("owner").await;
    let category = category(&site).await;
    let fields = [
        ("name", "Chess"),
        ("category_id", category.as_str()),
        ("rules", "one"),
        ("rules", " "),
        ("rules", "two"),
        ("rules", "three"),
    ];
    let made = site.form(Method::POST, "/api/communities", Some(&owner), &fields, &[]).await.ok();
    let community = made["community_id"].as_i64().unwrap();
    let at = format!("/api/communities/{community}");
    let rules = async || site.get(&at, &owner).await.ok()["rules"].as_array().unwrap().clone();
    let texts =
        |rules: &[Value]| rules.iter().map(|rule| rule["text"].as_str().unwrap().to_owned()).collect::<Vec<_>>();
    let before = rules().await;
    assert_eq!(texts(&before), ["one", "two", "three"]);

    let kept = format!("{},{}", before[2]["id"], before[0]["id"]);
    edit(&site, community, &owner, "Chess", &[("keep_rule_ids", &kept), ("new_rules", "four")], &[]).await.ok();
    assert_eq!(texts(&rules().await), ["three", "one", "four"]);

    // A rule that is gone or belongs elsewhere changes nothing, and the new banner is not kept.
    let gone = before[1]["id"].to_string();
    let picture = photo();
    edit(&site, community, &owner, "Renamed", &[("keep_rule_ids", &gone)], &[("banner", "b.png", &picture)])
        .await
        .refused(400, "bad_rules");
    assert_eq!(texts(&rules().await), ["three", "one", "four"]);
    assert_eq!(site.get(&at, &owner).await.ok()["name"], "Chess");
    assert!(site.stored.names().is_empty(), "{:?}", site.stored.names());

    let ten: Vec<(&str, &str)> = std::iter::repeat_n(("new_rules", "rule"), 10).collect();
    edit(&site, community, &owner, "Chess", &ten, &[]).await.ok();
    assert_eq!(rules().await.len(), 10);
    let all: Vec<String> = rules().await.iter().map(|rule| rule["id"].to_string()).collect();
    let all = all.join(",");
    edit(&site, community, &owner, "Chess", &[("keep_rule_ids", &all), ("new_rules", "eleven")], &[])
        .await
        .refused(400, "too_many_rules");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_private_community_opens_only_when_confirmed(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, outsider) = (site.student("owner").await, site.student("outsider").await);
    let community = site.community(&owner, "Secret", "PRIVATE").await;
    let thread = write_in(&site, community, &owner, "between us").await;
    let post = format!("/api/threads/{thread}");

    edit(&site, community, &owner, "Secret", &[("visibility", "PUBLIC")], &[]).await.refused(400, "confirm_public");
    assert!(!site.get(&post, &outsider).await.status.is_success());
    edit(&site, community, &owner, "Secret", &[("visibility", "PUBLIC"), ("confirm_public", "true")], &[]).await.ok();
    assert_eq!(site.get(&post, &outsider).await.ok()["id"], thread);
    edit(&site, community, &owner, "Secret", &[("visibility", "PRIVATE")], &[]).await.ok();
    assert!(!site.get(&post, &outsider).await.status.is_success(), "closed again at once");
}
