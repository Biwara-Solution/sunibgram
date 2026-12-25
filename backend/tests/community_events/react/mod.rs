use super::*;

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
