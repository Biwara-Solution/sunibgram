use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn codes_are_few_and_end(db: PgPool) {
    let site = Site::with(db, |config| config.codes_per_day = 12).await;
    let ana = site.student("ana").await;
    send_code(&site, "who@binus.ac.id", "FORGOT_PASSWORD").await.refused(404, "email_not_found");
    for _ in 0..3 {
        send_code(&site, &ana.email, "FORGOT_PASSWORD").await.ok();
    }
    send_code(&site, &ana.email, "FORGOT_PASSWORD").await.refused(429, "too_many");
    let code = mailed_code(&site, &ana.email).await;
    assert_eq!(count(&site, "SELECT count(*) FROM verification_codes").await, 1, "a new code replaces the old");
    let stored: String = sqlx::query_scalar("SELECT code FROM verification_codes").fetch_one(site.db()).await.unwrap();
    assert!(!stored.contains(&code));
    sqlx::query("UPDATE verification_codes SET expires_at = now() - interval '1 second'")
        .execute(site.db())
        .await
        .unwrap();
    verify(&site, &ana.email, &code, "FORGOT_PASSWORD").await.refused(400, "code_expired");
    // A week later the job takes it.
    delete_old_codes::delete_old(site.app.clone()).await.unwrap();
    assert_eq!(count(&site, "SELECT count(*) FROM verification_codes").await, 1);
    sqlx::query("UPDATE verification_codes SET expires_at = now() - interval '8 days'")
        .execute(site.db())
        .await
        .unwrap();
    delete_old_codes::delete_old(site.app.clone()).await.unwrap();
    assert_eq!(count(&site, "SELECT count(*) FROM verification_codes").await, 0);

    // Three tries to verify in ten minutes, and one was used.
    for _ in 0..2 {
        verify(&site, &ana.email, "123456", "FORGOT_PASSWORD").await.refused(400, "code_expired");
    }
    verify(&site, &ana.email, "123456", "FORGOT_PASSWORD").await.refused(429, "too_many");

    // One address gets half of the codes of a day, and 3 are sent.
    for email in ["one@binus.ac.id", "two@binus.ac.id", "three@binus.ac.id"] {
        send_code(&site, email, "REGISTER").await.ok();
    }
    send_code(&site, "four@binus.ac.id", "REGISTER").await.refused(429, "too_many");
}

#[sqlx::test(migrations = "./migrations")]
async fn new_accounts_leave_codes_for_people_who_forgot_their_password(db: PgPool) {
    let site = Site::with(db, |config| config.codes_per_day = 12).await;
    let ana = site.student("ana").await;
    let day = Duration::from_secs(24 * 60 * 60);
    site.app.cache.count("ratelimit:verification_day_new:all", 10, day).await.unwrap();
    site.app.cache.count("ratelimit:verification_day:all", 10, day).await.unwrap();
    send_code(&site, "one@binus.ac.id", "REGISTER").await.refused(429, "too_many");
    for _ in 0..2 {
        send_code(&site, &ana.email, "FORGOT_PASSWORD").await.ok();
    }
    send_code(&site, &ana.email, "FORGOT_PASSWORD").await.refused(429, "too_many");
}

#[sqlx::test(migrations = "./migrations")]
async fn five_wrong_codes_stop_the_guessing(db: PgPool) {
    let site = Site::new(db).await;
    let email = "guess@binus.ac.id";
    let code = proven(&site, email, "REGISTER").await;
    for _ in 0..5 {
        register(&site, email, "guesser", other_than(&code), ("", ""), false).await.refused(400, "wrong_code");
    }
    register(&site, email, "guesser", &code, ("", ""), false).await.refused(429, "too_many");
}

#[sqlx::test(migrations = "./migrations")]
async fn guesses_at_the_same_moment_are_counted_too(db: PgPool) {
    let site = Site::new(db).await;
    let email = "guess@binus.ac.id";
    let code = proven(&site, email, "REGISTER").await;
    let wrong = other_than(&code);
    let tries = join_all((0..20).map(|_| register(&site, email, "guesser", wrong, ("", ""), false))).await;
    let looked_at = tries.iter().filter(|answer| answer.body["code"] == "wrong_code").count();
    assert!(looked_at <= 5, "{looked_at}");
    register(&site, email, "guesser", &code, ("", ""), false).await.refused(429, "too_many");
}
