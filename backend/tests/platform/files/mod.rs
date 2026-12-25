use super::*;
use sunibgram::platform::files;

#[sqlx::test(migrations = "./migrations")]
async fn a_file_is_deleted_only_after_its_row_is_gone(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let picture = crate::support::photo();
    let form = site.form(Method::POST, "/api/threads", Some(&ana), &[], &[("files", "a.png", &picture)]).await;
    let post = crate::support::post_id(&form.ok());
    files::delete_waiting(site.app.clone()).await.unwrap();
    assert_eq!(site.stored.names().len(), 1);
    site.delete(&format!("/api/threads/{post}"), &ana).await.ok();
    assert_eq!(number(&site, "SELECT count(*) FROM deleted_files").await, 1);
    assert_eq!(site.stored.names().len(), 1, "the job deletes it, not the request");
    files::delete_waiting(site.app.clone()).await.unwrap();
    assert!(site.stored.names().is_empty());
    assert_eq!(number(&site, "SELECT count(*) FROM deleted_files").await, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_file_that_cannot_be_deleted_now_is_deleted_later(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let picture = crate::support::photo();
    let form = site.form(Method::POST, "/api/threads", Some(&ana), &[], &[("files", "a.png", &picture)]).await;
    let post = crate::support::post_id(&form.ok());
    site.delete(&format!("/api/threads/{post}"), &ana).await.ok();

    site.stored.turn_off(true);
    files::delete_waiting(site.app.clone()).await.unwrap();
    assert_eq!(number(&site, "SELECT tries::bigint FROM deleted_files").await, 1);
    let form = site.form(Method::POST, "/api/threads", Some(&ana), &[], &[("files", "a.png", &picture)]).await;
    form.refused(500, "internal");
    assert_eq!(number(&site, "SELECT count(*) FROM threads").await, 0, "no post without its photo");
    site.write_post(&ana, "words still work").await;

    site.stored.turn_off(false);
    files::delete_waiting(site.app.clone()).await.unwrap();
    assert!(site.stored.names().is_empty());
    assert_eq!(number(&site, "SELECT count(*) FROM deleted_files").await, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_file_that_stays_for_a_day_makes_the_job_fail(db: PgPool) {
    let site = Site::new(db).await;
    site.stored.turn_off(true);
    site.app.files.drop(&["posts/x.png".to_owned()]).await;
    assert_eq!(number(&site, "SELECT count(*) FROM deleted_files").await, 1, "the job gets what cannot go now");
    files::delete_waiting(site.app.clone()).await.unwrap();
    site.run("UPDATE deleted_files SET created_at = now() - interval '2 days'").await;
    assert!(files::delete_waiting(site.app.clone()).await.is_err());
    site.stored.turn_off(false);
    files::delete_waiting(site.app.clone()).await.unwrap();
}
