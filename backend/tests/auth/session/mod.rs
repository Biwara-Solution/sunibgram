use super::*;
use sunibgram::platform::session;

#[sqlx::test(migrations = "./migrations")]
async fn a_token_does_not_renew_itself_and_logout_ends_the_session(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    login(&site, &ana.email, "Wrong-pass1").await.refused(401, "wrong_login");
    login(&site, "nobody@binus.ac.id", PASSWORD).await.refused(401, "wrong_login");
    let answer = login(&site, " ANA@binus.ac.id", PASSWORD).await;
    let phone = secret(&answer);
    let body = answer.ok();
    assert_eq!(body["kept"], false);
    let token = body["access_token"].as_str().unwrap();
    let claims = session::read_token("a secret for tests", token).unwrap();
    assert_eq!(claims.sid, session::id_of(&phone));
    let stored: String =
        sqlx::query_scalar("SELECT string_agg(id, ' ') FROM sessions").fetch_one(site.db()).await.unwrap();
    assert!(!stored.contains(&phone), "the database keeps only a hash");
    assert_eq!(refresh(&site, &claims.sid).await.ok()["access_token"], Value::Null);

    assert!(refresh(&site, &phone).await.ok()["access_token"].is_string());
    let nobody = site.send(Method::POST, "/api/auth/refresh", None, None, None).await.ok();
    assert_eq!(nobody["access_token"], Value::Null);

    site.send(Method::GET, "/api/user-settings/me", Some(token), None, None).await.ok();
    site.send(Method::POST, "/api/auth/logout", None, Some(&phone), None).await.ok();
    site.send(Method::GET, "/api/user-settings/me", Some(token), None, None).await.refused(401, "signed_out");
    let after = refresh(&site, &phone).await;
    assert!(set_cookie(&after).contains("Max-Age=0"), "{}", set_cookie(&after));
    assert_eq!(after.ok()["access_token"], Value::Null);
    site.get("/api/user-settings/me", &ana).await.ok();
}

#[sqlx::test(migrations = "./migrations")]
async fn a_session_ends_after_90_days_however_often_it_is_used(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    sqlx::query("UPDATE sessions SET created_at = now() - interval '89 days'").execute(site.db()).await.unwrap();
    assert!(refresh(&site, &ana.secret).await.ok()["access_token"].is_string());
    let late: bool = sqlx::query_scalar("SELECT valid_until <= created_at + interval '90 days' FROM sessions")
        .fetch_one(site.db())
        .await
        .unwrap();
    assert!(late, "the end does not move past 90 days");
    sqlx::query("UPDATE sessions SET valid_until = now() - interval '1 minute'").execute(site.db()).await.unwrap();
    assert_eq!(refresh(&site, &ana.secret).await.ok()["access_token"], Value::Null);
    delete_old_sessions::delete_old_sessions(site.app.clone()).await.unwrap();
    assert_eq!(count(&site, "SELECT count(*) FROM sessions").await, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn another_website_cannot_sign_a_visitor_in_or_out(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    for path in
        ["/api/auth/login", "/api/auth/register", "/api/auth/forgot-password", "/api/auth/refresh", "/api/auth/logout"]
    {
        let request = Request::builder()
            .method(Method::POST)
            .uri(path)
            .header(header::ORIGIN, "http://evil.test")
            .header(header::COOKIE, format!("sid={}", ana.secret))
            .body(Body::empty())
            .unwrap();
        site.ask(request).await.refused(403, "foreign_page");
    }
    site.get("/api/user-settings/me", &ana).await.ok();
    // Nothing but a browser has cookies to misuse, and a browser always names its page.
    let request = Request::builder()
        .method(Method::POST)
        .uri("/api/auth/refresh")
        .header(header::COOKIE, format!("sid={}", ana.secret))
        .body(Body::empty())
        .unwrap();
    assert!(site.ask(request).await.ok()["access_token"].is_string());
    let own = Request::builder()
        .method(Method::POST)
        .uri("/api/auth/logout")
        .header(header::ORIGIN, ORIGIN)
        .body(Body::empty())
        .unwrap();
    site.ask(own).await.ok();
}
