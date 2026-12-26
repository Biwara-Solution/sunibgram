use super::*;
use sunibgram::features::activity::delete_old_notices;

#[sqlx::test(migrations = "./migrations")]
async fn old_notices_go_after_half_a_year_and_requests_stay(db: PgPool) {
    let site = Site::new(db).await;
    let ana = site.student("ana").await;
    let bella = site.student("bella").await;
    run(
        &site,
        &format!(
            "INSERT INTO notifications (type, sender_user_id, recipient_user_id, reference_id, created_at)
        SELECT kind, {1}, {0}, reference, now() - age * interval '1 day'
        FROM (VALUES ('follow', 1, 181), ('follow', 2, 179), ('follow_request', 3, 400),
            ('community_request', 4, 400), ('mention', 5, 400)) old (kind, reference, age)",
            ana.id, bella.id
        ),
    )
    .await;
    delete_old_notices::delete_old(site.app.clone()).await.unwrap();
    let left: String =
        sqlx::query_scalar("SELECT string_agg(reference_id::text, ' ' ORDER BY reference_id) FROM notifications")
            .fetch_one(site.db())
            .await
            .unwrap();
    assert_eq!(left, "2 3 4");
}
