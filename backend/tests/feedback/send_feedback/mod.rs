use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn feedback_keeps_at_most_four_photos(db: PgPool) {
    let site = Site::new(db).await;
    let (admin, who) = (site.admin("boss").await, site.student("who").await);
    let picture = photo();
    let photos: Vec<(&str, &str, &[u8])> = (0..5).map(|_| ("files", "a.png", picture.as_slice())).collect();

    send(&site, &who, "bug", "too many", &photos).await.refused(422, "too_many_files");
    send(&site, &who, "praise", "x", &photos[..1]).await.refused(400, "bad_request");
    send(&site, &who, "bug", " ", &photos[..1]).await.refused(400, "body_required");
    send(&site, &who, "bug", &"a".repeat(5001), &photos[..1]).await.refused(400, "body_too_long");
    let mixed: [(&str, &str, &[u8]); 2] = [("files", "a.png", &picture), ("files", "b.png", b"not a photo")];
    assert!(!send(&site, &who, "bug", "x", &mixed).await.status.is_success());
    assert!(site.stored.names().is_empty(), "{:?}", site.stored.names());

    send(&site, &who, "bug", " it broke ", &photos[..4]).await.ok();
    let list = site.get("/api/feedback", &admin).await.ok();
    assert_eq!(bodies(&list), ["it broke"]);
    assert_eq!(list["data"][0]["images"].as_array().unwrap().len(), 4);
    assert_eq!(list["data"][0]["author"], json!({ "user_id": who.id, "username": "who" }));
}
