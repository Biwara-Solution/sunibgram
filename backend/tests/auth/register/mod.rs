use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_student_signs_up_with_a_code_and_is_signed_in(db: PgPool) {
    let site = Site::new(db).await;
    let email = "ana.new@binus.ac.id";
    send_code(&site, "ana@gmail.com", "REGISTER").await.refused(400, "email_domain");
    send_code(&site, email, "REGISTER").await.ok();
    let code = mailed_code(&site, email).await;
    register(&site, email, "ana_new", &code, ("", ""), false).await.refused(400, "code_not_verified");
    verify(&site, email, other_than(&code), "REGISTER").await.refused(400, "wrong_code");
    verify(&site, email, &code, "REGISTER").await.ok();
    register(&site, email, "ana_new", other_than(&code), ("", ""), false).await.refused(400, "wrong_code");
    for (change, refusal) in [
        (("terms_accepted", "false"), "terms_required"),
        (("confirm_password", "Secret-pass2"), "passwords_differ"),
        (("faculty_id", "999"), "faculty_not_found"),
        // "All regions" is for events only.
        (("faculty_location_id", "1"), "campus_not_found"),
    ] {
        register(&site, email, "ana_new", &code, change, true).await.refused(400, refusal);
    }
    assert!(site.stored.names().is_empty(), "a refused form stores nothing");

    let answer = register(&site, " Ana.New@BINUS.ac.id ", "ana_new", &code, ("", ""), true).await;
    assert_eq!(answer.status.as_u16(), 201, "{}", answer.body);
    assert!(answer.body["access_token"].is_string());
    let cookie = set_cookie(&answer);
    for part in ["HttpOnly", "SameSite=Lax", "Path=/", "Max-Age=604800"] {
        assert!(cookie.contains(part), "{cookie}");
    }
    assert!(!cookie.contains("Secure"));
    assert!(site.stored.names().iter().any(|name| name.starts_with("media/avatar/")), "{:?}", site.stored.names());
    assert_eq!(count(&site, "SELECT count(*) FROM verification_codes").await, 0, "a code works once");
    let free = site.send(Method::GET, "/api/auth/username-available?username=ANA_New", None, None, None).await.ok();
    assert_eq!(free["available"], false);
    send_code(&site, email, "REGISTER").await.refused(400, "email_taken");
}

#[sqlx::test(migrations = "./migrations")]
async fn two_sign_ups_at_once_make_one_account_and_leave_no_photos(db: PgPool) {
    let site = Site::new(db).await;
    let email = "twice@binus.ac.id";
    let code = proven(&site, email, "REGISTER").await;
    let (one, two) = tokio::join!(
        register(&site, email, "first_one", &code, ("", ""), true),
        register(&site, email, "second_one", &code, ("", ""), true),
    );
    assert_eq!([&one, &two].iter().filter(|answer| answer.status.is_success()).count(), 1);
    assert_eq!(count(&site, "SELECT count(*) FROM users").await, 1);
    assert_eq!(site.stored.names().len(), 2, "only the photos of the account that exists: {:?}", site.stored.names());
}
