use axum::http::Method;
use futures_util::future::join_all;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::site::{Answer, Person, Site, ids, photo, post_id};

/// Every member is counted once.
async fn count_is_right(site: &Site, community: i64) -> i64 {
    let rows = site.number(&format!("SELECT count(*) FROM community_members WHERE community_id = {community}")).await;
    let counted =
        site.number(&format!("SELECT member_count::bigint FROM communities WHERE community_id = {community}")).await;
    assert_eq!(counted, rows, "the count of members");
    rows
}

async fn category(site: &Site) -> String {
    let id: uuid::Uuid = sqlx::query_scalar("SELECT id FROM categories LIMIT 1").fetch_one(site.db()).await.unwrap();
    id.to_string()
}

async fn set_role(site: &Site, community: i64, who: &Person, whom: &Person, role: &str) -> Answer {
    site.patch(&format!("/api/communities/{community}/members/{}/role", whom.id), who, json!({ "role": role })).await
}

async fn ban(site: &Site, community: i64, who: &Person, whom: i64, reason: &str) -> Answer {
    site.put(&format!("/api/communities/{community}/bans/{whom}"), who, json!({ "reason": reason })).await
}

async fn write_in(site: &Site, community: i64, who: &Person, content: &str) -> i64 {
    let path = format!("/api/communities/{community}/threads");
    post_id(&site.form(Method::POST, &path, Some(who), &[("content", content)], &[]).await.ok())
}

/// Sends the whole form of an edit.
async fn edit(
    site: &Site,
    community: i64,
    who: &Person,
    name: &str,
    more: &[(&str, &str)],
    files: &[(&str, &str, &[u8])],
) -> Answer {
    let category = category(site).await;
    let mut fields = vec![("name", name), ("category_id", category.as_str())];
    fields.extend_from_slice(more);
    site.form(Method::PUT, &format!("/api/communities/{community}"), Some(who), &fields, files).await
}

#[sqlx::test(migrations = "./migrations")]
async fn only_an_admin_of_a_community_manages_it(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, member, stranger) =
        (site.student("owner").await, site.student("member").await, site.student("stranger").await);
    let community = site.community(&owner, "Chess", "PUBLIC").await;
    site.join(community, &owner, &member).await;
    let thread = write_in(&site, community, &owner, "first").await;
    let at = format!("/api/communities/{community}");

    for who in [&member, &stranger] {
        edit(&site, community, who, "Taken over", &[], &[]).await.refused(403, "community_admins_only");
        site.delete(&at, who).await.refused(403, "community_admins_only");
        site.get(&format!("{at}/bans"), who).await.refused(403, "community_admins_only");
        site.get(&format!("{at}/requests"), who).await.refused(403, "community_admins_only");
        ban(&site, community, who, owner.id, "").await.refused(403, "community_admins_only");
        site.delete(&format!("{at}/bans/{}", owner.id), who).await.refused(403, "community_admins_only");
        for answer in ["approve", "decline"] {
            let path = format!("{at}/requests/{}/{answer}", stranger.id);
            site.post(&path, who, Value::Null).await.refused(403, "community_admins_only");
        }
        site.post(&format!("{at}/threads/{thread}/pin"), who, Value::Null).await.refused(403, "community_admins_only");
        site.delete(&format!("{at}/threads/{thread}/unpin"), who).await.refused(403, "community_admins_only");
        site.delete(&format!("{at}/threads/{thread}"), who).await.refused(403, "community_admins_only");
        site.delete(&format!("{at}/members/{}", owner.id), who).await.refused(403, "cannot_manage");
        set_role(&site, community, who, who, "ADMIN").await.refused(403, "cannot_manage");
    }
    set_role(&site, community, &owner, &stranger, "ADMIN").await.refused(404, "member_not_found");
    set_role(&site, community, &owner, &member, "OWNER").await.refused(400, "bad_request");
    site.delete("/api/communities/999999", &owner).await.refused(404, "community_not_found");
    site.delete(&format!("{at}/leave"), &stranger).await.refused(404, "member_not_found");
    assert_eq!(count_is_right(&site, community).await, 2);
    assert_eq!(site.get(&at, &stranger).await.ok()["name"], "Chess");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_newer_admin_cannot_manage_an_older_one(db: PgPool) {
    let site = Site::new(db).await;
    let (first, second, third) =
        (site.student("first").await, site.student("second").await, site.student("third").await);
    let community = site.community(&first, "Chess", "PUBLIC").await;
    site.join(community, &first, &second).await;
    site.join(community, &first, &third).await;

    set_role(&site, community, &first, &first, "MEMBER").await.refused(400, "only_community_admin");
    site.delete(&format!("/api/communities/{community}/leave"), &first).await.refused(400, "only_community_admin");
    set_role(&site, community, &first, &second, "ADMIN").await.ok();

    set_role(&site, community, &second, &first, "MEMBER").await.refused(403, "cannot_manage");
    site.delete(&format!("/api/communities/{community}/members/{}", first.id), &second)
        .await
        .refused(403, "cannot_manage");
    ban(&site, community, &second, first.id, "").await.refused(400, "remove_admin_first");
    ban(&site, community, &first, second.id, "").await.refused(400, "remove_admin_first");

    let members = site.get(&format!("/api/communities/{community}/members"), &second).await.ok();
    assert_eq!(ids(&members["data"], "user_id"), [first.id, second.id, third.id], "admins first");
    let manages: Vec<bool> =
        members["data"].as_array().unwrap().iter().map(|one| one["can_manage"].as_bool().unwrap()).collect();
    assert_eq!(manages, [false, false, true]);

    set_role(&site, community, &first, &second, "MEMBER").await.ok();
    assert_eq!(site.get(&format!("/api/communities/{community}"), &second).await.ok()["role"], "MEMBER");
    // An admin again later is newer than one who became admin before.
    set_role(&site, community, &first, &third, "ADMIN").await.ok();
    set_role(&site, community, &first, &second, "ADMIN").await.ok();
    set_role(&site, community, &second, &third, "MEMBER").await.refused(403, "cannot_manage");
    set_role(&site, community, &third, &second, "MEMBER").await.ok();
}

#[sqlx::test(migrations = "./migrations")]
async fn two_admins_who_leave_at_once_leave_one_behind(db: PgPool) {
    let site = Site::new(db).await;
    let (first, second) = (site.student("first").await, site.student("second").await);
    for name in ["One", "Two", "Three"] {
        let community = site.community(&first, name, "PUBLIC").await;
        site.join(community, &first, &second).await;
        set_role(&site, community, &first, &second, "ADMIN").await.ok();
        let leave = format!("/api/communities/{community}/leave");
        let (a, b) = tokio::join!(site.delete(&leave, &first), site.delete(&leave, &second));
        assert_ne!(a.status.is_success(), b.status.is_success(), "{} and {}", a.body, b.body);
        assert_eq!(count_is_right(&site, community).await, 1);
        let admins =
            format!("SELECT count(*) FROM community_members WHERE community_id = {community} AND role = 'ADMIN'");
        assert_eq!(site.number(&admins).await, 1);
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn joining_and_being_banned_at_once_ends_banned(db: PgPool) {
    let site = Site::new(db).await;
    let owner = site.student("owner").await;
    let community = site.community(&owner, "Chess", "PUBLIC").await;
    let join = format!("/api/communities/{community}/join");
    for name in ["a", "b", "c", "d"] {
        let who = site.student(name).await;
        let (_, banned) = tokio::join!(site.post(&join, &who, Value::Null), ban(&site, community, &owner, who.id, ""));
        banned.ok();
        assert_eq!(count_is_right(&site, community).await, 1);
        site.post(&join, &who, Value::Null).await.refused(403, "banned");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn a_ban_takes_membership_pin_request_and_invitations(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, member, asking) =
        (site.student("owner").await, site.student("member").await, site.student("asking").await);
    let community = site.community(&owner, "Secret", "PRIVATE").await;
    let at = format!("/api/communities/{community}");
    site.join(community, &owner, &member).await;
    site.post(&format!("{at}/pin"), &member, Value::Null).await.ok();
    site.post(&format!("{at}/requests"), &asking, Value::Null).await.ok();
    let invited = member.id.to_string();
    let fields = [
        ("title", "Meeting"),
        ("start_time", "2030-01-01 10:00"),
        ("end_time", "2030-01-01 11:00"),
        ("invitee_user_ids", invited.as_str()),
    ];
    site.form(Method::POST, &format!("{at}/community-events"), Some(&owner), &fields, &[]).await.ok();

    ban(&site, community, &owner, member.id, &"a".repeat(201)).await.refused(400, "reason_too_long");
    ban(&site, community, &owner, 999_999_999, "").await.refused(404, "user_not_found");
    ban(&site, community, &owner, member.id, &"a".repeat(200)).await.ok();
    ban(&site, community, &owner, member.id, "again").await.ok();
    ban(&site, community, &owner, asking.id, "").await.ok();

    assert_eq!(count_is_right(&site, community).await, 1);
    for table in ["user_community_pins", "community_requests", "community_event_invitees"] {
        assert_eq!(site.number(&format!("SELECT count(*) FROM {table}")).await, 0, "{table}");
    }
    let seen = site.get(&at, &member).await.ok();
    assert_eq!((&seen["is_banned"], &seen["role"], &seen["is_requested"]), (&json!(true), &json!(""), &json!(false)));
    site.post(&format!("{at}/requests"), &member, Value::Null).await.refused(403, "banned");
    site.post(&format!("{at}/requests/{}/approve", asking.id), &owner, Value::Null)
        .await
        .refused(404, "request_not_found");

    let banned = site.get(&format!("{at}/bans?limit=1"), &owner).await.ok();
    let rest = site.get(&format!("{at}/bans?limit=1&cursor=2"), &owner).await.ok();
    let mut both = ids(&banned["data"], "user_id");
    both.extend(ids(&rest["data"], "user_id"));
    both.sort();
    assert_eq!(both, [member.id, asking.id]);

    site.delete(&format!("{at}/bans/{}", member.id), &owner).await.ok();
    site.delete(&format!("{at}/bans/{}", member.id), &owner).await.refused(404, "ban_not_found");
    site.join(community, &owner, &member).await;
    assert_eq!(count_is_right(&site, community).await, 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_request_is_answered_once(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, asking, outsider) =
        (site.student("owner").await, site.student("asking").await, site.student("outsider").await);
    let community = site.community(&owner, "Secret", "PRIVATE").await;
    let open = site.community(&owner, "Open", "PUBLIC").await;
    let at = format!("/api/communities/{community}");
    let ask = format!("{at}/requests");
    let approve = format!("{at}/requests/{}/approve", asking.id);
    let decline = format!("{at}/requests/{}/decline", asking.id);

    site.post(&format!("{at}/join"), &asking, Value::Null).await.refused(400, "community_private");
    site.post(&format!("/api/communities/{open}/requests"), &asking, Value::Null)
        .await
        .refused(400, "community_public");
    site.post(&ask, &owner, Value::Null).await.refused(400, "already_member");
    site.post(&ask, &asking, Value::Null).await.ok();
    site.post(&ask, &asking, Value::Null).await.refused(400, "request_pending");
    assert_eq!(site.get(&at, &asking).await.ok()["is_requested"], true);
    site.post(&decline, &owner, Value::Null).await.ok();
    site.post(&decline, &owner, Value::Null).await.refused(404, "request_not_found");
    site.post(&approve, &owner, Value::Null).await.refused(404, "request_not_found");
    assert_eq!(site.get(&at, &asking).await.ok()["is_requested"], false);

    site.post(&ask, &asking, Value::Null).await.ok();
    let waiting = site.get(&ask, &owner).await.ok();
    assert_eq!(ids(&waiting["data"], "user_id"), [asking.id]);
    let (a, b) = tokio::join!(site.post(&approve, &owner, Value::Null), site.post(&approve, &owner, Value::Null));
    assert_ne!(a.status.is_success(), b.status.is_success(), "{} and {}", a.body, b.body);
    assert_eq!(count_is_right(&site, community).await, 2);
    site.delete(&ask, &asking).await.refused(404, "request_not_found");

    site.post(&ask, &outsider, Value::Null).await.ok();
    site.delete(&ask, &outsider).await.ok();
    site.delete(&ask, &outsider).await.refused(404, "request_not_found");

    // A block with the person who made it keeps someone out, whoever blocked whom.
    site.block(&owner, &outsider).await;
    site.post(&ask, &outsider, Value::Null).await.refused(403, "blocked");
}

#[sqlx::test(migrations = "./migrations")]
async fn who_is_in_a_private_community_is_for_its_members(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, member, outsider) =
        (site.student("owner").await, site.student("member").await, site.student("outsider").await);
    let community = site.community(&owner, "Secret", "PRIVATE").await;
    site.join(community, &owner, &member).await;
    let at = format!("/api/communities/{community}/members");

    site.get(&at, &outsider).await.refused(403, "members_only");
    site.get(&format!("{at}?role=MEMBER"), &outsider).await.refused(403, "members_only");
    let admins = site.get(&format!("{at}?role=admin"), &outsider).await.ok();
    assert_eq!(ids(&admins["data"], "user_id"), [owner.id]);
    let found = site.get(&format!("{at}?q=memb"), &member).await.ok();
    assert_eq!(ids(&found["data"], "user_id"), [member.id]);
    let found = site.get(&format!("{at}?q=%25"), &member).await.ok();
    assert!(ids(&found["data"], "user_id").is_empty(), "a percent sign is a letter");

    // A block hides them from each other, but an admin still has to be able to remove them.
    site.block(&member, &owner).await;
    assert_eq!(ids(&site.get(&at, &member).await.ok()["data"], "user_id"), [member.id]);
    assert_eq!(ids(&site.get(&at, &owner).await.ok()["data"], "user_id"), [owner.id, member.id]);
    site.leaves(&member).await;
    assert_eq!(ids(&site.get(&at, &owner).await.ok()["data"], "user_id"), [owner.id]);
}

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

#[sqlx::test(migrations = "./migrations")]
async fn posts_of_a_private_community_are_for_its_members(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, member, outsider) =
        (site.student("owner").await, site.student("member").await, site.student("outsider").await);
    let community = site.community(&owner, "Secret", "PRIVATE").await;
    site.join(community, &owner, &member).await;
    let thread = write_in(&site, community, &owner, "between us").await;
    let at = format!("/api/communities/{community}/threads");

    assert_eq!(ids(&site.get(&at, &member).await.ok()["data"], "id"), [thread]);
    site.get(&at, &outsider).await.refused(403, "members_only");
    site.get(&format!("{at}/media"), &outsider).await.refused(403, "members_only");
    site.get(&format!("/api/threads/{thread}/chain"), &outsider).await.refused(403, "post_hidden");
    assert!(!site.get(&format!("/api/threads/{thread}"), &outsider).await.status.is_success());
    site.form(Method::POST, &at, Some(&outsider), &[("content", "let me in")], &[]).await.refused(403, "members_only");

    site.delete(&format!("/api/communities/{community}/members/{}", member.id), &owner).await.ok();
    site.get(&at, &member).await.refused(403, "members_only");
    assert!(!site.get(&format!("/api/threads/{thread}"), &member).await.status.is_success());
}

#[sqlx::test(migrations = "./migrations")]
async fn posts_of_a_removed_member_stay_until_an_admin_takes_them_out(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, member) = (site.student("owner").await, site.student("member").await);
    for (name, visibility) in [("Open", "PUBLIC"), ("Secret", "PRIVATE")] {
        let community = site.community(&owner, name, visibility).await;
        site.join(community, &owner, &member).await;
        let thread = write_in(&site, community, &member, "mine").await;
        let at = format!("/api/communities/{community}");
        site.delete(&format!("{at}/members/{}", member.id), &owner).await.ok();
        assert_eq!(ids(&site.get(&format!("{at}/threads"), &owner).await.ok()["data"], "id"), [thread]);
        site.delete(&format!("{at}/threads/{thread}"), &owner).await.ok();
        assert!(ids(&site.get(&format!("{at}/threads"), &owner).await.ok()["data"], "id").is_empty());
        // It stays on the profile only when everyone could read it before.
        let left = site.number(&format!("SELECT count(*) FROM threads WHERE thread_id = {thread}")).await;
        assert_eq!(left, i64::from(visibility == "PUBLIC"), "{visibility}");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn the_pinned_post_is_first_and_shown_once(db: PgPool) {
    let site = Site::new(db).await;
    let owner = site.student("owner").await;
    let community = site.community(&owner, "Chess", "PUBLIC").await;
    let elsewhere = site.community(&owner, "Go", "PUBLIC").await;
    let mut posts = Vec::new();
    for content in ["a", "b", "c"] {
        posts.push(write_in(&site, community, &owner, content).await);
    }
    let other = write_in(&site, elsewhere, &owner, "other").await;
    let at = format!("/api/communities/{community}/threads");

    site.post(&format!("{at}/{other}/pin"), &owner, Value::Null).await.refused(400, "not_in_community");
    site.delete(&format!("{at}/{}/unpin", posts[0]), &owner).await.refused(400, "not_pinned");
    site.post(&format!("{at}/{}/pin", posts[0]), &owner, Value::Null).await.ok();
    site.post(&format!("{at}/{}/pin", posts[0]), &owner, Value::Null).await.refused(400, "already_pinned");

    let mut page = site.get(&format!("{at}?limit=1"), &owner).await.ok();
    assert_eq!(page["data"][0]["pinned_by_admin"], true);
    let mut seen = ids(&page["data"], "id");
    while let Some(next) = page["meta"]["next_cursor"].as_str().map(str::to_owned) {
        page = site.get(&format!("{at}?limit=1&cursor={next}"), &owner).await.ok();
        seen.extend(ids(&page["data"], "id"));
    }
    assert_eq!(seen, [posts[0], posts[2], posts[1]]);

    site.delete(&format!("{at}/{}/unpin", posts[0]), &owner).await.ok();
    let page = site.get(&at, &owner).await.ok();
    assert_eq!(ids(&page["data"], "id"), [posts[2], posts[1], posts[0]]);
}

#[sqlx::test(migrations = "./migrations")]
async fn at_most_three_communities_stay_on_top(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, who) = (site.student("owner").await, site.student("who").await);
    let mut communities = Vec::new();
    for name in ["One", "Two", "Three", "Four", "Five"] {
        communities.push(site.community(&owner, name, "PUBLIC").await);
    }
    let secret = site.community(&owner, "Secret", "PRIVATE").await;
    let pin = |community: i64| format!("/api/communities/{community}/pin");

    site.post(&pin(secret), &who, Value::Null).await.refused(400, "members_only");
    let paths: Vec<String> = communities.iter().map(|&id| pin(id)).collect();
    let answers = join_all(paths.iter().map(|path| site.post(path, &who, Value::Null))).await;
    assert_eq!(answers.iter().filter(|answer| answer.status.is_success()).count(), 3);
    for answer in answers.into_iter().filter(|answer| !answer.status.is_success()) {
        answer.refused(400, "too_many_pins");
    }
    let pins = format!("SELECT count(*) FROM user_community_pins WHERE user_id = {}", who.id);
    assert_eq!(site.number(&pins).await, 3);

    let lowest = format!("SELECT min(community_id) FROM user_community_pins WHERE user_id = {}", who.id);
    let pinned = site.number(&lowest).await;
    site.post(&pin(pinned), &who, Value::Null).await.refused(400, "already_pinned");
    site.delete(&format!("/api/communities/{pinned}/unpin"), &who).await.ok();
    site.delete(&format!("/api/communities/{pinned}/unpin"), &who).await.refused(400, "not_pinned");

    // Leaving takes the pin along.
    site.join(pinned, &owner, &who).await;
    site.post(&pin(pinned), &who, Value::Null).await.ok();
    site.delete(&format!("/api/communities/{pinned}/leave"), &who).await.ok();
    assert_eq!(site.number(&pins).await, 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_deleted_community_takes_everything_and_queues_its_files(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, member) = (site.student("owner").await, site.student("member").await);
    let category = category(&site).await;
    let picture = photo();
    let fields = [("name", "Chess"), ("category_id", category.as_str()), ("rules", "Be kind")];
    let made =
        site.form(Method::POST, "/api/communities", Some(&owner), &fields, &[("banner", "b.png", &picture)]).await.ok();
    let community = made["community_id"].as_i64().unwrap();
    let at = format!("/api/communities/{community}");
    site.join(community, &owner, &member).await;
    site.form(
        Method::POST,
        &format!("{at}/threads"),
        Some(&member),
        &[("content", "a board")],
        &[("files", "board.png", &picture)],
    )
    .await
    .ok();
    let event = [("title", "Match"), ("start_time", "2030-01-01 10:00"), ("end_time", "2030-01-01 11:00")];
    site.form(Method::POST, &format!("{at}/community-events"), Some(&owner), &event, &[("banner", "e.png", &picture)])
        .await
        .ok();
    assert!(!site.stored.names().is_empty());

    site.delete(&at, &owner).await.ok();
    site.get(&at, &member).await.refused(404, "community_not_found");
    for table in ["communities", "community_members", "community_rules", "community_events", "threads"] {
        assert_eq!(site.number(&format!("SELECT count(*) FROM {table}")).await, 0, "{table}");
    }
    let written = format!(
        "SELECT count(*) FROM deletions WHERE kind = 'community' AND name = 'Chess' AND actor_user_id = {}",
        owner.id
    );
    assert_eq!(site.number(&written).await, 1);
    assert_eq!(site.number("SELECT count(*) FROM deleted_files").await, 3, "two banners and a photo");
    sunibgram::core::files::delete_waiting(site.app.clone()).await.unwrap();
    assert!(site.stored.names().is_empty(), "{:?}", site.stored.names());
}

#[sqlx::test(migrations = "./migrations")]
async fn a_ban_takes_the_pin_of_someone_who_never_joined(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, visitor) = (site.student("owner").await, site.student("visitor").await);
    let community = site.community(&owner, "Chess", "PUBLIC").await;
    site.post(&format!("/api/communities/{community}/pin"), &visitor, Value::Null).await.ok();

    ban(&site, community, &owner, visitor.id, "").await.ok();
    assert_eq!(site.number("SELECT count(*) FROM user_community_pins").await, 0, "it takes one of the three places");
}
