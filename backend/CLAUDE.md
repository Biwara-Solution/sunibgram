# CLAUDE.md: backend

The server of Sunibgram: Rust, axum, sqlx with Postgres, Redis, and any storage that speaks S3. It also gives out the built website. Read [docs/system_design.md](../docs/system_design.md) before you change how something is kept or sent, and [docs/database.md](../docs/database.md) before you change a table or a query.

## Folders

```
src/
  main.rs
  app/                    start, routes, jobs, demo data: the only place that knows every feature
  platform/               cache, db, error, files, http, jobs, limits, live, mail, session: knows no feature
  features/<feature>/
    mod.rs                the routes of the feature
    <what they share>.rs  for example posts/post.rs, posts/visible.rs
    <use case>/mod.rs     one thing a person can do: its route, its rules and its SQL together
migrations/               the tables
loadtest/                 k6, see its README
tests/<feature>/<use case>/
```

Rules, checked by `tests/structure`:
- One use case for each folder. A pair that undoes itself, such as like and unlike, is one.
- 400 lines for a file at most, 600 for a test. Split by use case, never into "part 2".
- No folder or file named `utils`, `helpers`, `common`, `shared`, `misc`, `services` or `models`.
- `platform` never uses a feature.

There are no interfaces or layers around the database. There is one database, the SQL is checked while building, and the tests use a real one.

## Add a use case

1. A folder in the feature, with a function that takes `State(app)`, `me: Me` and the rest of the request, and returns `Result<Json<...>>`.
2. A line in `routes` of the feature. Creating something by hand goes behind `once`, so a second try does not make it twice.
3. A test in `tests/<feature>/<use case>/`. `Site::new(db)` gives a whole server without a port.
4. New SQL: `cargo sqlx prepare -- --all-targets`, and commit `.sqlx`.
5. A new error code needs its words in `frontend/src/lib/platform/errors/errorText.ts`.

## Patterns

- **Changes** use `app.write`, lists use `app.read`. A row and its counter change in one transaction, and the counter only when a row was really added or removed. Lock first (`posts::post::hold`), also before a delete, see `docs/database.md`.
- **After a change of a post** call `posts::forget`, of a person `people::forget`, of something in lists of people `cache.forget_tags`. After `commit`, never before.
- **A new copy** is read with `cache.look` and `fill`, `or_read`, `tagged` or `shared_list`. `cache.set` is only for what exists in Redis alone.
- **After a commit nothing returns an error.** The change is there, and an error makes people do it again. Log it and go on, as `send_message` does.
- **Errors**: `invalid`, `forbidden`, `not_found` and the others in `platform/error.rs`, with a code that never changes. What broke inside goes to the log, and people get "internal error".
- **Lists of posts** always go through `posts::list` with a `Filter`. It has the privacy rules (`posts/visible.rs`): blocks, mutes, private accounts, communities, archive, 24-hour posts. A new reason to hide a post goes there.
- **People who are leaving** (`users.delete_after`) are hidden everywhere at once. A list of people must leave them out. An empty name means a deleted account.
- **A new counter or file column** needs a line in `auth/delete_account`, and a counter one in `loadtest/counts.sql`. A new table about a person needs one in `auth/export_account`.
- **Notices**: `activity::tell` after the change was saved. It runs in the background and follows blocks, mutes and settings.
- **Live events**: `app.live.send(&people, event, data)`. Send to people, never to a room, so someone who left gets nothing.
- **Files**: `app.files.store_all` before the transaction, and `drop` when it fails. Files of deleted rows are deleted by a job.
- **Messages** are encrypted with the key of their room (`messages/crypto.rs`). Never log them.
- **For You**: `posts/for_you/candidates.rs` gathers, `rank.rs` holds every number. Change `docs/feed_algorithm.md` and the page `/about/algorithm` with it. `rank/answers.json` holds the order that students know.
- **Demo data** (`SEED_DEV`) is in `app/seed`.

## Tests

`DATABASE_URL` in `backend/.env` is used while building and for the tests, which make a new database for each test. `TEST_REDIS_ADDR` is a Redis that holds nothing else, 127.0.0.1:6399 when empty. The one of the app is on 6379.

```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings
docker run --rm -d --name sunibgram-test-redis -p 127.0.0.1:6399:6379 redis:8-alpine
cargo test
```
