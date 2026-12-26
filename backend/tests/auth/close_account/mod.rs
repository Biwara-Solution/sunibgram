use super::*;
use sunibgram::features::auth::close_account;
use sunibgram::features::auth::delete_account;
use sunibgram::platform::session;

#[sqlx::test(migrations = "./migrations")]
async fn a_closed_account_stays_hidden_until_an_admin_opens_it(db: PgPool) {
    let site = Site::new(db).await;
    let admin = site.admin("boss").await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    let close = |user: i64, reason: &'static str| close_account::close(&site.app, admin.id, user, reason);
    assert!(close(ana.id, "  ").await.unwrap_err().is("reason_required"));
    assert!(
        close_account::close(&site.app, admin.id, ana.id, &"a".repeat(501)).await.unwrap_err().is("reason_too_long")
    );
    assert!(close(admin.id, "spam").await.is_err(), "an admin cannot be closed");
    assert!(close(999, "spam").await.unwrap_err().is("user_not_found"));
    assert!(close_account::reopen(&site.app, ana.id).await.unwrap_err().is("not_closed"));
    site.get("/api/user-settings/me", &ana).await.ok();

    close(ana.id, "spam").await.unwrap();
    site.get("/api/user-settings/me", &ana).await.refused(401, "signed_out");
    site.get(&format!("/api/profile/{}", ana.id), &bella).await.refused(404, "user_not_found");
    login(&site, &ana.email, PASSWORD).await.refused(403, "account_closed");
    login(&site, &ana.email, "Wrong-pass1").await.refused(401, "wrong_login");
    assert!(!session::open(&site.app, ana.id, "late").await.unwrap(), "a login that began before gets no session");
    assert!(!keep_account::keep(&site.app, ana.id).await.unwrap(), "the owner cannot open it");
    send_code(&site, &ana.email, "REGISTER").await.refused(400, "email_taken");
    assert!(close(ana.id, "again").await.unwrap_err().is("cannot_close"));
    delete_account::delete_due(site.app.clone()).await.unwrap();
    assert_eq!(count(&site, "SELECT count(*) FROM users").await, 3);
    assert!(site.emails().await.iter().any(|mail| mail["subject"] == "Your Sunibgram account is closed"));

    close_account::reopen(&site.app, ana.id).await.unwrap();
    login(&site, &ana.email, PASSWORD).await.ok();
    site.get(&format!("/api/profile/{}", ana.id), &bella).await.ok();
}
