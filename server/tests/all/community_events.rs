use axum::http::Method;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::site::{Answer, Person, Site, ids, photo};

/// The form of an event. Times are "2030-01-01 10:00".
async fn send_event(
    site: &Site,
    method: Method,
    path: &str,
    who: &Person,
    (start, end): (&str, &str),
    invited: Option<&[i64]>,
    files: &[(&str, &str, &[u8])],
) -> Answer {
    let invited: Option<Vec<String>> = invited.map(|ids| ids.iter().map(i64::to_string).collect());
    let mut fields = vec![("title", "Meeting"), ("start_time", start), ("end_time", end)];
    if let Some(invited) = &invited {
        if invited.is_empty() {
            fields.push(("invitee_user_ids", ""));
        }
        fields.extend(invited.iter().map(|id| ("invitee_user_ids", id.as_str())));
    }
    site.form(method, path, Some(who), &fields, files).await
}

const LATER: (&str, &str) = ("2030-01-01 10:00", "2030-01-01 11:00");

async fn make(site: &Site, community: i64, admin: &Person, invited: &[i64]) -> i64 {
    let path = format!("/api/communities/{community}/community-events");
    let made = send_event(site, Method::POST, &path, admin, LATER, Some(invited), &[]).await.ok();
    made["id"].as_i64().unwrap()
}

async fn comment(site: &Site, event: i64, who: &Person, content: &str) -> Answer {
    site.post(&format!("/api/community-events/{event}/comments"), who, json!({ "content": content })).await
}

async fn listed(site: &Site, community: i64, who: &Person) -> Vec<i64> {
    let list = site.get(&format!("/api/communities/{community}/community-events"), who).await.ok();
    ids(&list["data"], "id")
}

/// Who got a notice of this type about this event, after the work that follows an answer.
async fn told(site: &Site, kind: &str, event: i64) -> Vec<i64> {
    site.settled().await;
    sqlx::query_scalar("SELECT recipient_user_id FROM notifications WHERE type = $1 AND reference_id = $2 ORDER BY 1")
        .bind(kind)
        .bind(event)
        .fetch_all(site.db())
        .await
        .unwrap()
}

/// Such a person may not open the event, comment on it, or react to it.
async fn refused_everything(site: &Site, event: i64, who: &Person) {
    let at = format!("/api/community-events/{event}");
    site.get(&at, who).await.refused(403, "event_hidden");
    site.get(&format!("{at}/comments"), who).await.refused(403, "event_hidden");
    comment(site, event, who, "hello").await.refused(403, "event_hidden");
    site.put(&format!("{at}/reaction"), who, json!({ "emoji": "👍" })).await.refused(403, "event_hidden");
}

#[sqlx::test(migrations = "./migrations")]
async fn only_admins_and_guests_see_an_event(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, guest, member, outsider) = (
        site.student("owner").await,
        site.student("guest").await,
        site.student("member").await,
        site.student("outsider").await,
    );
    let community = site.community(&owner, "Chess", "PUBLIC").await;
    site.join(community, &owner, &guest).await;
    site.join(community, &owner, &member).await;
    let event = make(&site, community, &owner, &[guest.id, outsider.id]).await;
    let at = format!("/api/community-events/{event}");

    assert_eq!(site.get(&at, &owner).await.ok()["is_admin"], true);
    assert_eq!(site.get(&at, &guest).await.ok()["is_admin"], false);
    site.get(&at, &outsider).await.ok();
    assert_eq!(listed(&site, community, &owner).await, [event]);
    assert_eq!(listed(&site, community, &outsider).await, [event], "invited and no member of a public one");
    assert!(listed(&site, community, &member).await.is_empty());
    refused_everything(&site, event, &member).await;
    for who in [&guest, &member] {
        send_event(&site, Method::PUT, &at, who, LATER, None, &[]).await.refused(403, "community_admins_only");
        site.delete(&at, who).await.refused(403, "community_admins_only");
        let new = format!("/api/communities/{community}/community-events");
        send_event(&site, Method::POST, &new, who, LATER, None, &[]).await.refused(403, "community_admins_only");
    }

    site.put(&format!("/api/communities/{community}/bans/{}", guest.id), &owner, json!({})).await.ok();
    refused_everything(&site, event, &guest).await;
    assert!(listed(&site, community, &guest).await.is_empty());
    site.get("/api/community-events/999999", &owner).await.refused(404, "event_not_found");
}

#[sqlx::test(migrations = "./migrations")]
async fn leaving_a_private_community_ends_its_invitations(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, guest) = (site.student("owner").await, site.student("guest").await);
    let community = site.community(&owner, "Secret", "PRIVATE").await;
    site.join(community, &owner, &guest).await;
    let event = make(&site, community, &owner, &[guest.id]).await;
    site.get(&format!("/api/community-events/{event}"), &guest).await.ok();

    site.delete(&format!("/api/communities/{community}/leave"), &guest).await.ok();
    refused_everything(&site, event, &guest).await;
    assert!(listed(&site, community, &guest).await.is_empty());
    let shown = site.get(&format!("/api/community-events/{event}"), &owner).await.ok();
    assert!(ids(&shown["invitees"], "user_id").is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn only_people_who_may_come_can_be_invited(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, banned, outsider) =
        (site.student("owner").await, site.student("banned").await, site.student("outsider").await);
    let community = site.community(&owner, "Secret", "PRIVATE").await;
    site.put(&format!("/api/communities/{community}/bans/{}", banned.id), &owner, json!({})).await.ok();
    let path = format!("/api/communities/{community}/community-events");
    let picture = photo();
    let banner: [(&str, &str, &[u8]); 1] = [("banner", "b.png", &picture)];

    for (who, code) in
        [(outsider.id, "invitee_not_member"), (banned.id, "invitee_banned"), (999_999_999, "invalid_invitee")]
    {
        send_event(&site, Method::POST, &path, &owner, LATER, Some(&[who]), &banner).await.refused(400, code);
    }
    let backwards = ("2030-01-01 11:00", "2030-01-01 10:00");
    send_event(&site, Method::POST, &path, &owner, backwards, None, &banner).await.refused(400, "end_before_start");
    assert_eq!(site.number("SELECT count(*) FROM community_events").await, 0);
    assert!(site.stored.names().is_empty(), "{:?}", site.stored.names());

    let event = make(&site, community, &owner, &[]).await;
    let at = format!("/api/community-events/{event}");
    send_event(&site, Method::PUT, &at, &owner, LATER, Some(&[outsider.id]), &banner)
        .await
        .refused(400, "invitee_not_member");
    assert!(site.stored.names().is_empty(), "{:?}", site.stored.names());
}

#[sqlx::test(migrations = "./migrations")]
async fn a_withdrawn_invitation_takes_its_notice_along(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, one, two) = (site.student("owner").await, site.student("one").await, site.student("two").await);
    let community = site.community(&owner, "Chess", "PUBLIC").await;
    let event = make(&site, community, &owner, &[one.id, two.id, two.id]).await;
    let at = format!("/api/community-events/{event}");
    assert_eq!(told(&site, "community_event_invite", event).await, [one.id, two.id]);

    send_event(&site, Method::PUT, &at, &owner, LATER, Some(&[two.id]), &[]).await.ok();
    assert_eq!(told(&site, "community_event_invite", event).await, [two.id]);
    // A form without the field keeps the guests, an empty one takes them all out.
    let kept = send_event(&site, Method::PUT, &at, &owner, LATER, None, &[]).await.ok();
    assert_eq!(ids(&kept["invitees"], "user_id"), [two.id]);
    let none = send_event(&site, Method::PUT, &at, &owner, LATER, Some(&[]), &[]).await.ok();
    assert!(ids(&none["invitees"], "user_id").is_empty());
    assert!(told(&site, "community_event_invite", event).await.is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn a_mention_tells_only_people_who_may_see_the_event(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, guest, second, member, _outsider) = (
        site.student("owner").await,
        site.student("guest").await,
        site.student("second").await,
        site.student("member").await,
        site.student("outsider").await,
    );
    let community = site.community(&owner, "Chess", "PUBLIC").await;
    site.join(community, &owner, &member).await;
    let event = make(&site, community, &owner, &[guest.id, second.id]).await;

    comment(&site, event, &guest, "@member @outsider @owner @second look").await.ok();
    assert_eq!(told(&site, "community_event_mention", event).await, [owner.id, second.id]);
    site.run("DELETE FROM notifications").await;

    comment(&site, event, &guest, "@all come").await.ok();
    assert!(told(&site, "community_event_mention", event).await.is_empty(), "only an admin calls everyone");
    comment(&site, event, &owner, "@all come").await.ok();
    assert_eq!(told(&site, "community_event_mention", event).await, [guest.id, second.id]);
}

#[sqlx::test(migrations = "./migrations")]
async fn comments_are_counted_and_a_deleted_one_is_unpinned(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, guest, other) = (site.student("owner").await, site.student("guest").await, site.student("other").await);
    let community = site.community(&owner, "Chess", "PUBLIC").await;
    let event = make(&site, community, &owner, &[guest.id, other.id]).await;
    let elsewhere = make(&site, community, &owner, &[]).await;
    let at = format!("/api/community-events/{event}");

    comment(&site, event, &guest, "  ").await.refused(400, "comment_required");
    comment(&site, event, &guest, &"a".repeat(2001)).await.refused(400, "comment_too_long");
    let first = comment(&site, event, &guest, "I come").await.ok()["id"].as_i64().unwrap();
    let second = comment(&site, event, &other, "me too").await.ok()["id"].as_i64().unwrap();
    let one = format!("{at}/comments/{first}");

    let page = site.get(&format!("{at}/comments?limit=1"), &guest).await.ok();
    assert_eq!(ids(&page["data"], "id"), [second]);
    let rest = site.get(&format!("{at}/comments?limit=1&cursor=2"), &guest).await.ok();
    assert_eq!(ids(&rest["data"], "id"), [first]);

    site.put(&one, &other, json!({ "content": "not mine" })).await.refused(403, "not_yours");
    site.put(&one, &owner, json!({ "content": "not mine" })).await.refused(403, "not_yours");
    site.delete(&one, &other).await.refused(403, "not_yours");
    assert_eq!(site.put(&one, &guest, json!({ "content": "I will come" })).await.ok()["content"], "I will come");
    site.post(&format!("{one}/pin"), &guest, Value::Null).await.refused(403, "community_admins_only");
    site.post(&format!("/api/community-events/{elsewhere}/comments/{first}/pin"), &owner, Value::Null)
        .await
        .refused(404, "comment_not_found");
    site.post(&format!("{one}/pin"), &owner, Value::Null).await.ok();
    let shown = site.get(&at, &guest).await.ok();
    assert_eq!((&shown["pinned_comment"]["id"], &shown["comment_count"]), (&json!(first), &json!(2)));
    site.delete(&format!("{one}/pin"), &guest).await.refused(403, "community_admins_only");

    site.delete(&one, &guest).await.ok();
    site.delete(&one, &guest).await.refused(404, "comment_not_found");
    let shown = site.get(&at, &guest).await.ok();
    assert_eq!((&shown["pinned_comment"], &shown["comment_count"]), (&Value::Null, &json!(1)));
    site.delete(&format!("{at}/comments/{second}"), &owner).await.ok();
    assert_eq!(site.get(&at, &guest).await.ok()["comment_count"], 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn each_person_has_one_reaction(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, guest) = (site.student("owner").await, site.student("guest").await);
    let community = site.community(&owner, "Chess", "PUBLIC").await;
    let event = make(&site, community, &owner, &[guest.id]).await;
    let at = format!("/api/community-events/{event}");
    let react = async |who, emoji: &str| {
        site.put(&format!("{at}/reaction"), who, json!({ "emoji": emoji })).await.ok()["my_reaction"].clone()
    };

    assert_eq!(react(&guest, "👍").await, "👍");
    assert_eq!(react(&owner, "👍").await, "👍");
    assert_eq!(react(&guest, "🎉").await, "🎉");
    assert_eq!(react(&owner, "👍").await, "");
    let shown = site.get(&at, &guest).await.ok();
    assert_eq!(shown["reaction_summary"], json!([{ "emoji": "🎉", "count": 1 }]));
    assert_eq!(shown["my_reaction"], "🎉");
    site.put(&format!("{at}/reaction"), &guest, json!({ "emoji": " " })).await.refused(400, "emoji_required");
    site.put(&format!("{at}/reaction"), &guest, json!({ "emoji": "a".repeat(17) })).await.refused(400, "emoji_invalid");
}

#[sqlx::test(migrations = "./migrations")]
async fn what_comes_next_is_first_then_what_ended(db: PgPool) {
    let site = Site::new(db).await;
    let owner = site.student("owner").await;
    let community = site.community(&owner, "Chess", "PUBLIC").await;
    let path = format!("/api/communities/{community}/community-events");
    let mut made = Vec::new();
    for year in ["2020", "2031", "2021", "2030"] {
        let times = (format!("{year}-01-01 10:00"), format!("{year}-01-01 11:00"));
        let times = (times.0.as_str(), times.1.as_str());
        let event = send_event(&site, Method::POST, &path, &owner, times, None, &[]).await.ok();
        made.push(event["id"].as_i64().unwrap());
    }
    let want = [made[3], made[1], made[2], made[0]];
    assert_eq!(listed(&site, community, &owner).await, want);
    let mut seen = Vec::new();
    for page in 1..=3 {
        let list = site.get(&format!("{path}?limit=2&cursor={page}"), &owner).await.ok();
        seen.extend(ids(&list["data"], "id"));
    }
    assert_eq!(seen, want);

    site.delete(&format!("/api/community-events/{}", made[0]), &owner).await.ok();
    assert_eq!(listed(&site, community, &owner).await, want[..3]);
}
