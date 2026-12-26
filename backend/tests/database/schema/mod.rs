use super::*;

#[sqlx::test(migrations = "./migrations")]
async fn every_table_says_what_it_is(db: PgPool) {
    let site = Site::new(db).await;
    let silent: Vec<String> = sqlx::query_scalar(
        "SELECT c.relname::text FROM pg_class c WHERE c.relkind = 'r' AND c.relnamespace = 'public'::regnamespace
            AND c.relname <> '_sqlx_migrations' AND obj_description(c.oid) IS NULL",
    )
    .fetch_all(site.db())
    .await
    .unwrap();
    assert!(silent.is_empty(), "{silent:?}");
}

/// The names a query finds in the tables of the app.
async fn found(site: &Site, sql: &str) -> Vec<String> {
    sqlx::query_scalar(AssertSqlSafe(sql)).fetch_all(site.db()).await.unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn every_link_says_what_a_delete_does_and_has_an_index(db: PgPool) {
    let site = Site::new(db).await;
    let silent = "SELECT conrelid::regclass || '.' || conname FROM pg_constraint
        WHERE contype = 'f' AND connamespace = 'public'::regnamespace AND confdeltype = 'a'";
    assert_eq!(found(&site, silent).await, Vec::<String>::new(), "these have no ON DELETE");
    let slow = "SELECT c.conrelid::regclass || '.' || c.conname FROM pg_constraint c
        WHERE c.contype = 'f' AND c.connamespace = 'public'::regnamespace AND NOT EXISTS (
            SELECT 1 FROM pg_index i WHERE i.indrelid = c.conrelid AND i.indkey[0] = c.conkey[1])";
    assert_eq!(found(&site, slow).await, Vec::<String>::new(), "deleting the other row reads this whole table");
}

/// A new column of these kinds needs a line somewhere else, which nobody remembers.
#[sqlx::test(migrations = "./migrations")]
async fn every_file_is_deleted_and_every_count_is_checked(db: PgPool) {
    let site = Site::new(db).await;
    let lost = "SELECT c.table_name || '.' || c.column_name FROM information_schema.columns c
        WHERE c.table_schema = 'public' AND c.column_name LIKE '%object_name' AND c.table_name <> 'deleted_files'
            AND NOT EXISTS (SELECT 1 FROM pg_trigger t WHERE t.tgrelid = c.table_name::regclass
                AND pg_get_triggerdef(t.oid) LIKE '%' || c.column_name || '%')";
    assert_eq!(found(&site, lost).await, Vec::<String>::new(), "these files stay when the row goes");
    let counts = "SELECT table_name || '.' || column_name FROM information_schema.columns
        WHERE table_schema = 'public' AND (column_name LIKE '%\\_count' OR column_name LIKE 'total\\_%')";
    // Only ever go up, and nothing keeps the rows behind them.
    let unchecked = ["view_count", "share_count"];
    let checks: Vec<String> =
        DRIFT.split("UNION ALL").map(|check| check.split_whitespace().collect::<Vec<_>>().join(" ")).collect();
    let checked = |count: &str| {
        let (table, column) = count.split_once('.').unwrap();
        let (table, column) = (format!(" FROM {table} "), format!("WHERE {column} <>"));
        checks.iter().any(|check| check.contains(&table) && check.contains(&column))
    };
    let missing: Vec<String> = found(&site, counts)
        .await
        .into_iter()
        .filter(|count| !checked(count) && !unchecked.iter().any(|name| count.ends_with(name)))
        .collect();
    assert!(missing.is_empty(), "not in counts.sql: {missing:?}");
}
