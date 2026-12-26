use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn the_faculty_list_is_for_that_faculty(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    run(&site, &format!("UPDATE users SET faculty_id = 1 WHERE user_id = {}", ana.id)).await;
    run(&site, &format!("UPDATE users SET faculty_id = 2 WHERE user_id = {}", bella.id)).await;
    let mine = site.write_post(&ana, "ours").await;
    site.write_post(&bella, "theirs").await;
    assert_eq!(list(&site, &ana, "/api/threads/faculty?faculty_id=1").await, [mine]);
    site.get("/api/threads/faculty?faculty_id=2", &ana).await.refused(403, "other_faculty");
}
