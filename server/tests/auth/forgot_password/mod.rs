use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_forgotten_password_needs_the_code_and_signs_out_every_device(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let reset = |code: String, password: &'static str| {
        let body = json!({ "email": ana.email, "code": code, "new_password": password, "confirm_password": password });
        open(&site, "/api/auth/forgot-password", body)
    };
    send_code(&site, &ana.email, "FORGOT_PASSWORD").await.ok();
    let code = mailed_code(&site, &ana.email).await;
    reset(code.clone(), NEW_PASSWORD).await.refused(400, "code_not_verified");
    verify(&site, &ana.email, &code, "FORGOT_PASSWORD").await.ok();
    reset(String::new(), NEW_PASSWORD).await.refused(400, "wrong_code");
    reset(other_than(&code).into(), NEW_PASSWORD).await.refused(400, "wrong_code");
    reset(code.clone(), "short").await.refused(400, "password_too_short");
    reset(code.clone(), NEW_PASSWORD).await.ok();
    reset(code.clone(), "Third-pass-3").await.refused(400, "code_not_verified");
    site.get("/api/user-settings/me", &ana).await.refused(401, "signed_out");
    assert_eq!(refresh(&site, &ana.secret).await.ok()["access_token"], Value::Null);
    login(&site, &ana.email, PASSWORD).await.refused(401, "wrong_login");
    login(&site, &ana.email, NEW_PASSWORD).await.ok();
}
