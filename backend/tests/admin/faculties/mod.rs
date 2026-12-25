use super::*;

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
