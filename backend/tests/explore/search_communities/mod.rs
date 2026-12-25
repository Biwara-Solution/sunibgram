use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn communities_show_what_the_viewer_is_to_them(db: PgPool) {
    let site = Site::new(db).await;
    let (owner, viewer, extra) =
        (site.student("owner").await, site.student("viewer").await, site.student("extra").await);
    let big = site.community(&owner, "All about chess", "PUBLIC").await;
    let start = site.community(&owner, "Chess club", "PRIVATE").await;
    let joined = site.community(&owner, "Music", "PUBLIC").await;
    let banned = site.community(&owner, "Chess haters", "PUBLIC").await;
    site.join(big, &owner, &extra).await;
    site.join(joined, &owner, &viewer).await;
    site.put(&format!("/api/communities/{banned}/bans/{}", viewer.id), &owner, json!({})).await.ok();
    site.post(&format!("/api/communities/{start}/requests"), &viewer, Value::Null).await.ok();
    site.post(&format!("/api/communities/{joined}/pin"), &viewer, Value::Null).await.ok();
    let list = async |query: &str| site.get(&format!("/api/explore/communities{query}"), &viewer).await.ok();

    let named = list("?q=chess").await;
    assert_eq!(ids(&named["data"], "community_id"), [start, big], "a name that starts with the word is first");
    let first = &named["data"][0];
    assert_eq!(
        (&first["is_private"], &first["is_requested"], &first["is_join"]),
        (&json!(true), &json!(true), &json!(false))
    );
    let all = list("").await;
    assert_eq!(ids(&all["data"], "community_id"), [big, joined, start], "by size, then by age");
    let mine = list("?membership=joined").await;
    assert_eq!(ids(&mine["data"], "community_id"), [joined]);
    assert_eq!(mine["data"][0]["is_pinned"], true);
    let others = list("?membership=not_joined").await;
    assert_eq!(ids(&others["data"], "community_id"), [big, start]);

    let category = |name: &str| {
        let name = name.to_owned();
        let db = site.db().clone();
        async move {
            sqlx::query_scalar::<_, uuid::Uuid>("SELECT id FROM categories WHERE name = $1")
                .bind(name)
                .fetch_one(&db)
                .await
                .unwrap()
        }
    };
    let (sports, arts) = (category("Sports").await, category("Arts").await);
    site.run(&format!("UPDATE communities SET category_id = '{arts}'")).await;
    site.run(&format!("UPDATE communities SET category_id = '{sports}' WHERE community_id = {start}")).await;
    assert_eq!(ids(&list(&format!("?category={sports}")).await["data"], "community_id"), [start]);
    assert_eq!(ids(&list("?q=sport").await["data"], "community_id"), [start], "the name of the category too");
    site.get("/api/explore/communities?category=x", &viewer).await.refused(400, "invalid_category");
}
