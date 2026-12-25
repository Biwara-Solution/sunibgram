use super::*;
use sunibgram::features::admin::delete_old_actions::delete_old;

#[sqlx::test(migrations = "./migrations")]
async fn what_an_admin_changed_is_kept_for_a_year(db: PgPool) {
    let site = Site::new(db).await;
    let admin = site.admin("boss").await;
    site.get("/api/admin/roles", &admin).await.ok();
    site.post("/api/admin/roles", &admin, json!({ "name": "" })).await;
    site.post("/api/faculties", &admin, json!({ "faculty_name": "School of Chess" })).await.ok();
    let kept: Vec<(i64, String)> =
        sqlx::query_as("SELECT admin_id, action FROM admin_actions").fetch_all(site.db()).await.unwrap();
    assert_eq!(kept, [(admin.id, "POST /faculties".to_owned())], "reading and refused changes are not kept");
    delete_old(site.app.clone()).await.unwrap();
    assert_eq!(site.number("SELECT count(*) FROM admin_actions").await, 1);
    site.run("UPDATE admin_actions SET created_at = now() - interval '366 days'").await;
    delete_old(site.app.clone()).await.unwrap();
    assert_eq!(site.number("SELECT count(*) FROM admin_actions").await, 0);
}
