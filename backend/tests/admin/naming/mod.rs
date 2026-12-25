use super::*;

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
