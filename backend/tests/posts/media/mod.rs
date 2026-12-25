use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn photos_of_a_post_keep_their_order_and_leave_when_it_does(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let picture = photo();
    let one: (&str, &str, &[u8]) = ("files", "a.png", &picture);
    with_files(&site, &ana, &[], &[one; 5]).await.refused(422, "too_many_files");
    with_files(&site, &ana, &[], &[one, ("files", "b.exe", &picture)]).await.refused(400, "file_type");
    with_files(&site, &ana, &[], &[one, ("files", "b.png", b"<html>")]).await.refused(400, "file_type");
    let large = [picture.clone(), vec![0; 5 << 20]].concat();
    with_files(&site, &ana, &[], &[("files", "big.png", &large)]).await.refused(400, "file_too_large");
    assert!(site.stored.names().is_empty());

    let answer = with_files(&site, &ana, &[], &[one; 4]).await.ok();
    let post = post_id(&answer);
    let media: Vec<i64> =
        answer["media"].as_array().unwrap().iter().map(|media| media["media_id"].as_i64().unwrap()).collect();
    assert!(media.is_sorted() && media.len() == 4, "{media:?}");
    assert_eq!((&answer["media"][0]["width"], &answer["media"][0]["height"]), (&json!(64), &json!(48)));
    assert_eq!(site.stored.names().len(), 4);

    let edit = |fields: Vec<(&'static str, String)>| {
        let (site, ana) = (&site, &ana);
        async move {
            let fields: Vec<(&str, &str)> = fields.iter().map(|(name, value)| (*name, value.as_str())).collect();
            site.form(Method::PUT, &format!("/api/threads/{post}"), Some(ana), &fields, &[]).await
        }
    };
    edit(vec![("keep_media_ids", "999999".into())]).await.refused(404, "media_not_found");
    edit(vec![("keep_media_ids", "x".into())]).await.refused(400, "bad_request");
    edit(vec![("keep_media_ids", String::new())]).await.refused(400, "post_empty");
    edit(vec![("content", "words".into())]).await.ok();
    assert_eq!(read(&site, &ana, post).await.ok()["media"].as_array().unwrap().len(), 4, "nothing said, all stay");
    edit(vec![("content", "two".into()), ("keep_media_ids", format!("{},{}", media[0], media[2]))]).await.ok();
    let now = read(&site, &ana, post).await.ok();
    assert_eq!(now["media"].as_array().unwrap().len(), 2);
    assert_eq!(now["content"], "two");
    files::delete_waiting(site.app.clone()).await.unwrap();
    assert_eq!(site.stored.names().len(), 2);

    site.delete(&format!("/api/threads/{post}"), &ana).await.ok();
    files::delete_waiting(site.app.clone()).await.unwrap();
    assert!(site.stored.names().is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn a_video_and_a_gif_are_kept_as_they_are(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let film = b"\0\0\0\x14ftypisom\0\0\0\0isom\0\0\0\x08mdat";
    with_files(&site, &ana, &[], &[("files", "a.mp4", b"no film")]).await.refused(400, "file_type");
    let answer = with_files(&site, &ana, &[], &[("files", "a.mp4", film)]).await.ok();
    let stored = site.stored.names();
    assert!(stored.len() == 1 && stored[0].ends_with(".mp4"), "{stored:?}");
    let shown = read(&site, &ana, post_id(&answer)).await.ok();
    assert!(shown["media"][0]["url"].as_str().unwrap().ends_with(".mp4"), "{shown}");
}
