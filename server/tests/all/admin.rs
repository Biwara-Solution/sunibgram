use std::time::Duration;

use axum::http::Method;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::site::{Site, ids};

/// The id of the entry of a list with this name.
fn named(list: &Value, key: &str, name: &str) -> Value {
    let entry = list.as_array().unwrap().iter().find(|entry| entry[key] == name);
    entry.unwrap_or_else(|| panic!("no {name} in {list}")).clone()
}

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

#[sqlx::test(migrations = "./migrations")]
async fn faculties_and_campuses_are_read_without_signing_in(db: PgPool) {
    let site = Site::new(db).await;
    let get = async |path: &str| site.send(Method::GET, path, None, None, None).await.ok();
    let all = get("/api/faculties?limit=100").await;
    assert_eq!(all["meta"]["total"], site.number("SELECT count(*) FROM faculties").await);
    let page = get("/api/faculties?limit=2&page=2").await;
    assert_eq!(page["data"], json!(all["data"].as_array().unwrap()[2..4]));

    let campuses = get("/api/faculty-locations").await;
    assert!(campuses["data"].as_array().unwrap().iter().all(|campus| campus["is_all_regions"] == false));
    let with_all = get("/api/faculty-locations?include_all=true").await;
    assert_eq!(with_all["data"].as_array().unwrap().len(), campuses["data"].as_array().unwrap().len() + 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_name_is_used_once_and_what_is_in_use_stays(db: PgPool) {
    let site = Site::new(db).await;
    let (admin, student) = (site.admin("boss").await, site.student("student").await);
    let get = async |path: &str| site.get(path, &admin).await.ok();

    // The copy of each list is filled before it changes.
    get("/api/categories").await;
    get("/api/faculties").await;
    site.post("/api/categories", &admin, json!({ "name": " Chess " })).await.ok();
    site.post("/api/categories", &admin, json!({ "name": "cHeSs" })).await.refused(400, "name_taken");
    let chess = named(&get("/api/categories").await["data"], "name", "Chess")["id"].as_str().unwrap().to_owned();
    let at = format!("/api/categories/{chess}");
    site.put(&at, &admin, json!({ "name": "arts" })).await.refused(400, "name_taken");
    let community = site.community(&student, "Club", "PUBLIC").await;
    site.run(&format!("UPDATE communities SET category_id = '{chess}' WHERE community_id = {community}")).await;
    let used = get("/api/admin/categories").await;
    assert_eq!(named(&used["data"], "name", "Chess")["community_count"], 1);
    site.delete(&at, &admin).await.refused(400, "still_in_use");
    site.delete(&format!("/api/communities/{community}"), &student).await.ok();
    site.delete(&at, &admin).await.ok();
    site.delete(&at, &admin).await.refused(404, "category_not_found");
    let left = get("/api/categories").await;
    assert!(!left["data"].as_array().unwrap().iter().any(|one| one["name"] == "Chess"));

    site.post("/api/faculties", &admin, json!({ "faculty_name": "Chess School" })).await.ok();
    site.post("/api/faculties", &admin, json!({ "faculty_name": "chess school" })).await.refused(400, "name_taken");
    let faculties = get("/api/faculties?limit=100").await;
    let faculty = named(&faculties["data"], "faculty_name", "Chess School")["faculty_id"].clone();
    let at = format!("/api/faculties/{faculty}");
    site.run(&format!("UPDATE users SET faculty_id = {faculty} WHERE user_id = {}", student.id)).await;
    let used = get("/api/admin/faculties").await;
    assert_eq!(named(&used["data"], "faculty_name", "Chess School")["student_count"], 1);
    site.delete(&at, &admin).await.refused(400, "still_in_use");
    site.run("UPDATE users SET faculty_id = NULL").await;
    site.delete(&at, &admin).await.ok();
    site.put(&at, &admin, json!({ "faculty_name": "Gone" })).await.refused(404, "faculty_not_found");
}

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

#[sqlx::test(migrations = "./migrations")]
async fn clearing_the_cache_keeps_sign_ins_limits_and_emails(db: PgPool) {
    let site = Site::new(db).await;
    let admin = site.admin("boss").await;
    let hour = Duration::from_secs(60 * 60);
    let keys = ["session:x", "refresh:x", "ratelimit:x", "email:x", "topics", "person:x"];
    for key in keys {
        site.app.cache.set(key, &1, hour).await.unwrap();
    }
    let answer = site.post("/api/admin/cache/clear", &admin, Value::Null).await;
    // The mark that lets the next test use this Redis went with the rest.
    site.app.cache.set("only-for-tests", &1, hour * 24 * 30).await.unwrap();
    answer.ok();
    for key in keys {
        let kept = ["session:", "refresh:", "ratelimit:", "email:"].iter().any(|start| key.starts_with(start));
        assert_eq!(site.app.cache.get::<i64>(key).await.is_some(), kept, "{key}");
    }
    site.get("/api/admin/overview", &admin).await.ok();
}

#[sqlx::test(migrations = "./migrations")]
async fn admins_see_accounts_counts_and_tables(db: PgPool) {
    let site = Site::new(db).await;
    let (admin, sari, gone) = (site.admin("boss").await, site.student("sari").await, site.student("gone").await);
    site.community(&sari, "Chess", "PUBLIC").await;
    site.leaves(&gone).await;

    let all = site.get("/api/admin/users", &admin).await.ok();
    assert_eq!(ids(&all["data"], "user_id"), [sari.id, admin.id], "without who leaves by their own wish");
    assert_eq!(all["meta"]["total"], 2);
    let found = site.get("/api/admin/users?q=sari%40binus", &admin).await.ok();
    assert_eq!(ids(&found["data"], "user_id"), [sari.id]);
    let admins = site.get("/api/admin/users?role=admin", &admin).await.ok();
    assert_eq!(ids(&admins["data"], "user_id"), [admin.id]);
    site.get(&format!("/api/admin/users/{}", gone.id), &admin).await.refused(404, "user_not_found");

    let overview = site.get("/api/admin/overview", &admin).await.ok();
    assert_eq!((&overview["accounts"], &overview["communities"]), (&json!(3), &json!(1)));

    let schema = site.get("/api/admin/schema", &admin).await.ok();
    for table in schema["tables"].as_array().unwrap() {
        assert_ne!(table["about"], "", "{} has no comment", table["name"]);
    }
}
