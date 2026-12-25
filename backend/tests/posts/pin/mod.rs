use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn one_post_is_pinned_on_top_of_the_profile(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let old = site.write_post(&ana, "old").await;
    let middle = site.write_post(&ana, "middle").await;
    let new = site.write_post(&ana, "new").await;
    act(&site, &bella, old, "pin").await.refused(403, "not_yours");
    let answer = post_id(&reply(&site, &ana, old, "re").await.ok());
    act(&site, &ana, answer, "pin").await.refused(400, "cannot_pin");
    act(&site, &ana, middle, "pin").await.ok();
    act(&site, &ana, old, "pin").await.ok();
    let path = format!("/api/threads/user/{}", ana.id);
    let ids = async |path: String| {
        let list = site.get(&path, &bella).await.ok();
        let ids: Vec<i64> = list["data"].as_array().unwrap().iter().map(|post| post["id"].as_i64().unwrap()).collect();
        (ids, list)
    };
    let (first, list) = ids(path.clone()).await;
    assert_eq!(first, [old, new, middle]);
    assert_eq!(list["data"][0]["is_pin"], true);
    assert!(list["data"][1].get("is_pin").is_none());
    let (first, list) = ids(format!("{path}?limit=1")).await;
    assert_eq!(first, [old, new]);
    let cursor = list["meta"]["next_cursor"].as_str().unwrap();
    let (second, _) = ids(format!("{path}?limit=5&cursor={cursor}")).await;
    assert_eq!(second, [middle], "the pinned post shows once");
    undo(&site, &ana, old, "unpin").await.ok();
    assert_eq!(ids(path).await.0, [new, middle, old]);
}
