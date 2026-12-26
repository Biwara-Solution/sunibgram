use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_new_password_keeps_this_device_and_signs_out_the_others(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let other = login(&site, &ana.email, PASSWORD).await.ok()["access_token"].as_str().unwrap().to_owned();
    let body = json!({ "new_password": NEW_PASSWORD, "confirm_password": NEW_PASSWORD });
    site.put("/api/auth/change-password", &ana, body.clone()).await.refused(400, "code_not_verified");
    proven(&site, &ana.email, "CHANGE_PASSWORD").await;
    site.put("/api/auth/change-password", &ana, body).await.ok();
    site.get("/api/user-settings/me", &ana).await.ok();
    site.send(Method::GET, "/api/user-settings/me", Some(&other), None, None).await.refused(401, "signed_out");
    login(&site, &ana.email, NEW_PASSWORD).await.ok();
}
