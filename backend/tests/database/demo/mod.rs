use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn the_demo_data_loads_once_and_its_counters_equal_its_rows(db: PgPool) {
    let site = Site::with(db, |config| config.demo_password = Some("Demo-password-1".into())).await;
    seed::start(&site.app).await.unwrap();
    let rows = "SELECT (SELECT count(*) FROM users) + (SELECT count(*) FROM threads) + (SELECT count(*) FROM chats)";
    let made = number(&site, rows).await;
    assert!(made > 0);
    seed::start(&site.app).await.unwrap();
    assert_eq!(number(&site, rows).await, made);
    let drift: Vec<String> = sqlx::query_scalar(AssertSqlSafe(DRIFT)).fetch_all(site.db()).await.unwrap();
    assert!(drift.is_empty(), "{drift:?}");
}
