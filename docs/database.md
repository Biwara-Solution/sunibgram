# The database

For people who change a table or a query. The tables are in `backend/migrations/`, each with a sentence that says what it is for. Admin, Database shows the same sentences on the site. This page has what the SQL cannot say: why it is shaped this way, what was measured, and the rules for the next change.

Postgres 19. 60 tables.

## Shape

- **One post table.** `threads` holds posts, replies and reposts. A reply has `parent_id` (what it answers) and `root_id` (the first post of the conversation). A repost has `original_thread_id` and no text.
- **Counters live next to what they count**, for example `threads.like_count`. They change in the same transaction as the row they count, so they cannot drift. `loadtest/counts.sql` compares all of them, and the tests use it too.
- **Links have rules.** Every link between tables is a foreign key with a decision about deleting, so deleting an account or a post leaves nothing behind. Every foreign key has an index, because without one each delete reads the whole other table. A test checks both.
- **Rules are in the tables too**, not only in the code, where a mistake would be hard to repair: one repost for each person and post, one open report for each person and post, one vote for each poll, and a vote only for a choice of its own poll.
- **Large and often changed things are apart.** Views first go to the small table `new_views`. A job adds them to the posts every minute, so reading a post never waits for its counter.
- **What ends is deleted by a job**: seen posts after 30 days, old sessions, codes and notices, and files whose post is gone.
- **Secrets.** Passwords are bcrypt, session numbers are kept as a hash, and messages are encrypted with a key for each chat. Those keys are locked with `CHAT_MASTER_KEY`.

## What was measured

10,000 students, 200,000 posts, 450,000 messages, 800,000 likes, 400,000 follows and 1.4 million seen posts. Postgres 19 with 512 MB for shared data, on a laptop with 8 cores that also ran the test itself. A real server gives other numbers. What matters is the size of the difference.

| What | Before | After |
|---|---|---|
| Hundreds like one post at the same moment | 24% of all requests refused, reading takes 5.8 s | Nothing refused, reading takes 0.7 s |
| Planning the check "may this student see these posts" | 1.7 ms each time, a fifth of all work under load | 0.014 ms |
| Helpers for small queries (`max_parallel_workers_per_gather`) | Started for lists that take 5 ms | Off |
| A restart of Postgres under load | More than 12 s until `/health` was fine | About 1 s, 0.6% of requests refused in that minute |

Times under load are 95 of 100 answers.

Also looked at, and left as it is:

| What | Result |
|---|---|
| Tables read from start to end | Only small ones: users (2 to 3 ms), events, hashtags. An index would be slower |
| A query for each row of a list | None |
| Lists with `OFFSET` | Members of a community with 10,000 people: first page 18 ms, last page 46 ms. Search for people: 28 ms. A cursor would not be noticed |
| Indexes that the load test did not use | Each belongs to a link between tables or to a part of the app that the test does not visit. None was removed |
| For you | About 25 ms for around 850 posts, 45 to 55% of all database work. No step stands out. Fewer candidates would be faster, but would change the feed |

## Rules for the next change

**Tables**
1. A change is a new file in `backend/migrations/`. A file that ran somewhere is never edited: the server refuses to start when it differs. A change only adds: the version before must still work with it, so that you can go back. What is not used any more is removed one release later.
2. Every link is a foreign key with `ON DELETE` and an index that begins with it.
3. Choices and "only one" are in the table too. Lengths are checked by the app, and the column may be longer.
4. A table or column that needs explaining gets a `COMMENT`.

**Queries**
1. Write them with `sqlx::query!`. They are checked against the real tables when the code is built. After a change run `cargo sqlx prepare -- --all-targets`, so builds without a database work. GitHub checks that they still fit the tables.
2. Lists that grow (posts, messages, notices) go on from the last row with a cursor. `OFFSET` is only for short lists.
3. One query for a page, never one for each row. Give all ids at once: `= ANY($1)`.
4. Ask who may see a post in the database, with `posts::visible`. Never answer it from a copy.
5. **Lock before you insert.** When a change inserts a row that points to a post and also counts it, call `posts::post::hold` first. Without it, everyone who reads a popular post becomes slow. The same when a change deletes such a row: otherwise a like and an unlike at the same moment wait for each other, and one is refused.
6. Sort by something unique at the end, usually the id. Otherwise a post can appear twice or not at all between two pages.
7. For a new list, run `EXPLAIN (ANALYZE, BUFFERS)` on a database filled by `loadtest/seed.sql`. On a small one every query looks fast.
8. Values never go into the text of the SQL. The log shows slow queries without their values.

## Looking for a slow query

The server writes every query over 300 ms to its log. For all of them together, start Postgres with `shared_preload_libraries=pg_stat_statements` and ask:

```sql
CREATE EXTENSION IF NOT EXISTS pg_stat_statements;
SELECT calls, round(total_exec_time) AS ms, round(mean_exec_time::numeric, 1) AS mean, left(query, 100)
FROM pg_stat_statements ORDER BY total_exec_time DESC LIMIT 20;
```
