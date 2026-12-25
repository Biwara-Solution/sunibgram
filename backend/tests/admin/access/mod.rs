use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_student_reaches_no_admin_route(db: PgPool) {
    let site = Site::new(db).await;
    let student = site.student("student").await;
    let id = "00000000-0000-4000-8000-000000000000";
    let routes = [
        (Method::GET, "/admin/overview".to_owned()),
        (Method::POST, "/admin/cache/clear".to_owned()),
        (Method::GET, "/admin/users".to_owned()),
        (Method::GET, "/admin/users/1".to_owned()),
        (Method::POST, "/admin/users/1/close".to_owned()),
        (Method::POST, "/admin/users/1/reopen".to_owned()),
        (Method::GET, "/admin/schema".to_owned()),
        (Method::GET, "/admin/roles".to_owned()),
        (Method::POST, "/admin/roles".to_owned()),
        (Method::PUT, "/admin/roles/1".to_owned()),
        (Method::DELETE, "/admin/roles/1".to_owned()),
        (Method::GET, "/admin/faculties".to_owned()),
        (Method::GET, "/admin/categories".to_owned()),
        (Method::POST, "/faculties".to_owned()),
        (Method::PUT, "/faculties/1".to_owned()),
        (Method::DELETE, "/faculties/1".to_owned()),
        (Method::POST, "/categories".to_owned()),
        (Method::PUT, format!("/categories/{id}")),
        (Method::DELETE, format!("/categories/{id}")),
        (Method::POST, "/violations".to_owned()),
        (Method::PUT, format!("/violations/{id}")),
        (Method::DELETE, format!("/violations/{id}")),
        (Method::GET, "/events/admin".to_owned()),
        (Method::PATCH, format!("/events/{id}/approve")),
        (Method::PATCH, format!("/events/{id}/decline")),
        (Method::PATCH, format!("/events/{id}/revision")),
        (Method::GET, "/reports".to_owned()),
        (Method::GET, format!("/reports/{id}")),
        (Method::PUT, format!("/reports/{id}/status")),
        (Method::DELETE, format!("/reports/{id}/post")),
        (Method::GET, "/feedback".to_owned()),
        (Method::PATCH, format!("/feedback/{id}/status")),
    ];
    for (method, path) in routes {
        let path = format!("/api{path}");
        let body = (method != Method::GET).then(|| json!({ "name": "x", "status": "resolved", "reason": "x" }));
        let answer = site.send(method.clone(), &path, Some(&student.token), None, body).await;
        assert_eq!((answer.status.as_u16(), &answer.body["code"]), (403, &json!("admins_only")), "{method} {path}");
    }
    // Nothing of it happened.
    assert_eq!(site.number("SELECT count(*) FROM roles").await, 3);
}
