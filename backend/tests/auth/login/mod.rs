use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn ten_wrong_passwords_close_the_door_for_a_quarter_of_an_hour(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    for _ in 0..10 {
        login(&site, &ana.email, "Wrong-pass1").await.refused(401, "wrong_login");
    }
    let refused = login(&site, &ana.email, PASSWORD).await;
    assert!(refused.headers.contains_key(header::RETRY_AFTER));
    refused.refused(429, "too_many");
    login(&site, &bella.email, PASSWORD).await.ok();
}

#[sqlx::test(migrations = "./migrations")]
async fn wrong_passwords_at_the_same_moment_are_limited_too(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let guesses = join_all((0..30).map(|_| login(&site, &ana.email, "Wrong-pass1"))).await;
    let tried = guesses.iter().filter(|answer| answer.status.as_u16() == 401).count();
    assert!(tried <= 10, "{tried} passwords were tried at once, the limit is 10");
}

#[sqlx::test(migrations = "./migrations")]
async fn requests_from_one_address_and_refreshes_of_one_session_are_limited(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    // Making the person refreshed once, so 59 are left. Real ones can take longer than the minute they count for.
    let window = std::time::Duration::from_secs(300);
    let session = sunibgram::platform::session::id_of(&ana.secret);
    site.app.cache.count(&format!("ratelimit:auth_refresh:{session}"), 58, window).await.unwrap();
    refresh(&site, &ana.secret).await.ok();
    refresh(&site, &ana.secret).await.refused(429, "too_many");

    site.app.cache.count("ratelimit:auth_ip:127.0.0.1", 2999, window).await.unwrap();
    let ask = "/api/auth/username-available?username=someone";
    site.send(Method::GET, ask, None, None, None).await.ok();
    site.send(Method::GET, ask, None, None, None).await.refused(429, "too_many");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_sign_in_is_told_once_for_each_device_and_five_times_a_day(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let from = |device: &'static str| {
        let request = Request::builder()
            .method(Method::POST)
            .uri("/api/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::USER_AGENT, device)
            .body(Body::from(json!({ "email": ana.email, "password": PASSWORD }).to_string()))
            .unwrap();
        site.ask(request)
    };
    from("<b>phone</b>").await.ok();
    from("<b>phone</b>").await.ok();
    let emails = site.emails().await;
    assert_eq!(emails.len(), 1);
    assert!(emails[0]["body"].as_str().unwrap().contains("&lt;b&gt;phone"), "the name of a device is not HTML");
    for device in ["two", "three", "four", "five", "six", "seven"] {
        from(device).await.ok();
    }
    assert_eq!(site.emails().await.len(), 5);
}

#[sqlx::test(migrations = "./migrations")]
async fn emails_about_sign_ins_leave_room_for_the_codes(db: PgPool) {
    let site = Site::with(db, |config| config.codes_per_day = 20).await;
    for name in ["ana", "bella", "citra"] {
        let person = site.student(name).await;
        login(&site, &person.email, PASSWORD).await.ok();
    }
    assert_eq!(site.emails().await.len(), 2, "a tenth of the codes of a day");
}
