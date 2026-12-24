use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn admins_see_accounts_counts_and_tables(db: PgPool) {
    let site = Site::new(db).await;
    let (admin, sari, gone) = (site.admin("boss").await, site.student("sari").await, site.student("gone").await);
    site.community(&sari, "Chess", "PUBLIC").await;
    site.leaves(&gone).await;

    let all = site.get("/api/admin/users", &admin).await.ok();
    assert_eq!(ids(&all["data"], "user_id"), [sari.id, admin.id], "without who leaves by their own wish");
    assert_eq!(all["meta"]["total"], 2);
    let found = site.get("/api/admin/users?q=sari%40binus", &admin).await.ok();
    assert_eq!(ids(&found["data"], "user_id"), [sari.id]);
    let admins = site.get("/api/admin/users?role=admin", &admin).await.ok();
    assert_eq!(ids(&admins["data"], "user_id"), [admin.id]);
    site.get(&format!("/api/admin/users/{}", gone.id), &admin).await.refused(404, "user_not_found");

    let overview = site.get("/api/admin/overview", &admin).await.ok();
    assert_eq!((&overview["accounts"], &overview["communities"]), (&json!(3), &json!(1)));

    let schema = site.get("/api/admin/schema", &admin).await.ok();
    for table in schema["tables"].as_array().unwrap() {
        assert_ne!(table["about"], "", "{} has no comment", table["name"]);
    }
}
