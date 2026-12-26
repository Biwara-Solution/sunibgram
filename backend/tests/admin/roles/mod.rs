use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn built_in_roles_stay_as_they_are(db: PgPool) {
    let site = Site::new(db).await;
    let admin = site.admin("boss").await;
    let roles = site.get("/api/admin/roles", &admin).await.ok();
    for name in ["user", "admin"] {
        let at = format!("/api/admin/roles/{}", named(&roles, "name", name)["role_id"]);
        site.put(&at, &admin, json!({ "name": "renamed" })).await.refused(400, "role_built_in");
        site.delete(&at, &admin).await.refused(400, "role_built_in");
    }
    site.post("/api/admin/roles", &admin, json!({ "name": "USER" })).await.refused(400, "name_taken");
    site.post("/api/admin/roles", &admin, json!({ "name": " " })).await.refused(400, "name_required");
    let made = site.post("/api/admin/roles", &admin, json!({ "name": "tutor" })).await.ok();
    let at = format!("/api/admin/roles/{}", made["role_id"]);
    site.put(&at, &admin, json!({ "name": "lecturer" })).await.refused(400, "name_taken");
    assert_eq!(site.put(&at, &admin, json!({ "name": "mentor" })).await.ok()["name"], "mentor");
    site.run(&format!("UPDATE users SET role_id = {} WHERE user_id = {}", made["role_id"], admin.id)).await;
    // The token still says admin, and the role is now in use.
    site.delete(&at, &admin).await.refused(400, "still_in_use");
    site.run("UPDATE users SET role_id = (SELECT role_id FROM roles WHERE name = 'admin')").await;
    site.delete(&at, &admin).await.ok();
    site.delete(&at, &admin).await.refused(404, "role_not_found");
}
