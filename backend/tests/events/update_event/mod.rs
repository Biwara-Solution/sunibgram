use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn a_failed_upload_leaves_no_file_and_a_replaced_one_is_queued(db: PgPool) {
    let site = Site::new(db).await;
    let organiser = site.student("organiser").await;
    let picture = photo();
    let official = || Sent { kind: "official", ..Sent::default() };

    let bad_banner: [(&str, &str, &[u8]); 2] = [("document", "plan.pdf", PDF), ("banner", "b.png", b"not a photo")];
    assert!(!send(&site, Method::POST, "/api/events", &organiser, official(), &bad_banner).await.status.is_success());
    let bad_document: [(&str, &str, &[u8]); 2] = [("document", "plan.pdf", b"<html>"), ("banner", "b.png", &picture)];
    send(&site, Method::POST, "/api/events", &organiser, official(), &bad_document).await.refused(400, "document_type");
    let fields = [("title", "x"), ("start_time", "2030-01-01 10:00"), ("end_time", "2030-01-01 11:00")];
    site.form(Method::POST, "/api/events", Some(&organiser), &fields, &[("banner", "b.png", &picture)])
        .await
        .refused(400, "region_required");
    let mut wrong = fields.to_vec();
    wrong.push(("faculty_location_ids", "999999"));
    site.form(Method::POST, "/api/events", Some(&organiser), &wrong, &[("banner", "b.png", &picture)])
        .await
        .refused(400, "invalid_region");
    assert!(site.stored.names().is_empty(), "{:?}", site.stored.names());

    let files: [(&str, &str, &[u8]); 2] = [("document", "../plan.pdf", PDF), ("banner", "b.png", &picture)];
    let event = id(&send(&site, Method::POST, "/api/events", &organiser, official(), &files).await.ok());
    let at = format!("/api/events/{event}");
    assert_eq!(site.get(&at, &organiser).await.ok()["docs"][0]["name"], "plan.pdf");
    let first: (String, String) = sqlx::query_as("SELECT banner_object_name, document_object_name FROM events")
        .fetch_one(site.db())
        .await
        .unwrap();
    send(&site, Method::PUT, &at, &organiser, official(), &files).await.ok();
    let queued: Vec<String> =
        sqlx::query_scalar("SELECT object_name FROM deleted_files ORDER BY 1").fetch_all(site.db()).await.unwrap();
    let mut want = vec![first.0, first.1];
    want.sort();
    assert_eq!(queued, want);
}
