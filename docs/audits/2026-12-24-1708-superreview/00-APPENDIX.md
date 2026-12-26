# Appendix — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Known and deliberate, not findings

**Performance**

- Sorting for random suggestions: recorded shortcut, `backend/infrastructure/repository/explore/explore_repository.go:233`
- 300 matches per people-search source: recorded shortcut, `backend/infrastructure/repository/explore/explore_repository.go:57`
- Top ranks only the newest 1,000 matches: recorded shortcut, `backend/infrastructure/repository/thread/thread_list.go:24-26`
- Top replies are not cached: stated choice, `backend/infrastructure/repository/thread/thread_list.go:263-264`
- Weekly leaderboard reads all likes of the week: recorded shortcut, and the page is hidden, `backend/infrastructure/repository/trending_user/trending_user_repository.go:71-72`

**Scalability**

- Slow weekly leaderboard query: backend/infrastructure/repository/trending_user/trending_user_repository.go:71-72 records it as a shortcut, and the page is hidden on purpose.
- Slow account deletion by itself: backend/infrastructure/repository/user/account_deletion.go:147 records it. Only the locks are filed.
- Top lists that rank the newest 1,000 matches: backend/infrastructure/repository/thread/thread_list.go:24-26 records it.
- Open ports and simple passwords in docker-compose.yml: docs/GOING_LIVE.md:10 says they are for a local computer.

**Structure**

- Layer-first layout with a folder per feature in every layer (`backend/CLAUDE.md:7,235`), although commits since August touch a median of 6 folders.
- Merged packages for models with mutual GORM relations (`backend/CLAUDE.md:34`).
- One global stylesheet (frontend/CLAUDE.md, Stack).
- Hidden Leaderboard and Connect, with `shared/EmptyState.tsx`, which only Connect uses.
- Trend reports: the admin page is hidden on purpose (`frontend/next.config.ts:16`), so its unused routes are not counted.
- `application/helper` as the home for shared helpers (`backend/CLAUDE.md:201`).

**Database**

Paths are under `backend/`.
- No index on `chats.sender_id` and `notifications.sender_user_id`: marked shortcut (`infrastructure/repository/user/account_deletion.go:147`).
- Top lists rank only the newest 1,000 matches: documented (`infrastructure/repository/thread/thread_list.go:23-26`).
- Weekly trending reads all likes: marked shortcut, and the leaderboard is hidden (`infrastructure/repository/trending_user/trending_user_repository.go:71-72`).
- Random suggestions sort everyone: marked (`infrastructure/repository/explore/explore_repository.go:233`).
- At most 100 pending requests: marked (`infrastructure/repository/community_request/community_request_repository.go:15-17`).
- Empty trend tables: documented (`infrastructure/migration/sql/0017_admin.sql:70-72`).
- No foreign keys on `parent_id`, `root_id` and `original_thread_id`: documented (0001:70).

**Caching**

- Numbers of others stay old up to five minutes after an account is deleted — chosen in the comment at `backend/infrastructure/repository/user/account_deletion.go:144`.
- Renamed people on posts older than the newest 500 — chosen in `backend/CLAUDE.md:89`.
- For You ranks again when Redis is down — chosen in `backend/infrastructure/repository/thread/for_you.go:266-268`.

**Infrastructure**

- `postgres/postgres` and open ports 5440 and 6379: docs/GOING_LIVE.md:10.
- `deploy.yml` is manual and points to the old Amazon server: docs/GOING_LIVE.md:27.
- Old credentials in public commits: docs/GOING_LIVE.md:3 and :14 require new values.

I12 coverage, not defects. The sweep could not verify:
- Proxy and TLS: routes, limits and timeouts.
- Managed Postgres: `max_connections` and backups.
- Managed Redis: eviction and persistence.
- COS: bucket privacy, CORS and key scope.
- SMTP: sending limits, SPF and DKIM.
- DNS, the KLIPY dashboard, and `/opt/sunibgram-infra/scripts/deploy.sh`, which lives in another repository.

**Frontend**

- Leaderboard and Connect (hidden on purpose), and every `shortcut:` comment.
- Load speed and bundle size (Client delivery), authorization (Access).
- Password form showing "code is wrong" for any 400: the form checks the same password rules first, so I found no other 400 a student would reach.
- Composer crash after a 24-hour post, and paused offline mutations: both refuted by reading the code.

**Reliability**

- Late weekly leaderboard run stores the scores of "now" for an older week — the leaderboard is hidden on purpose, per the profile.
- Sign-in failing while Redis is down — sessions live in Redis by design, backend/CLAUDE.md.

**Events**

- Typing events lost while offline — stated as fine in frontend/lib/liveSocket.ts:18.
- Hidden leaderboard page — deliberate, per the profile. Only the job's data is reported.

**Access**

- Hidden Leaderboard and Connect pages: named by the caller, and visible in `frontend/next.config.ts:13-15`.
- Postgres and Redis with open ports in Compose: for the local computer only, `docs/GOING_LIVE.md`.
- An old admin password in public commits: already recorded in `docs/GOING_LIVE.md:14`.
- Post and profile photos open to anyone with the link: stated in `frontend/app/about/(text)/privacy/page.tsx:119-120`.

**Operability**

- `deploy.yml` pointing to the old server: `docs/GOING_LIVE.md:27`.
- `postgres/postgres` and open ports in compose: `docs/GOING_LIVE.md:10`.
- Correcting data and closing accounts by hand in SQL: `docs/GOING_LIVE.md:62-72`.
- `SEED_DEV` without a production guard: `docs/GOING_LIVE.md:15`.

**Tests and guards**

- Manual `deploy.yml` pointing at the old server: deliberate. Only the missing checks are reported.
- Leaderboard and Connect tests ranked low: both pages are hidden on purpose.

**Records and drift**

- `docs/feed_algorithm.md` describes the old feed: profile, already known drift.
- `postgres://` form of `TEST_DATABASE_URL` at `CLAUDE.md:69`: profile, already known drift.
- `deploy.yml` points to the old server; compose passwords and open ports: `docs/GOING_LIVE.md:10`, `:27`.
- Hidden Leaderboard and Connect pages: `frontend/CLAUDE.md:53`.

**Dependencies**

- `recharts` is used only by the Leaderboard page, which is hidden on purpose (profile, "Deliberate"; `frontend/next.config.ts:13-14`).
- `deploy.yml` being manual and pointing to the old server (profile, "Deliberate").
- Default passwords and open ports in `docker-compose.yml` (profile, "Deliberate"; `docs/GOING_LIVE.md:10`).

**Client delivery**

- Weight and look of Leaderboard and Connect: hidden on purpose (profile, "Deliberate").

**System design**

- Weekly leaderboard job and its tables: the pages are hidden on purpose (profile; `frontend/CLAUDE.md`).
- One folder per feature in every layer, with 54 service and 53 repository interface folders: chosen in `backend/CLAUDE.md`, "Strict Clean Architecture". Its daily cost is for Structure to weigh.
- Old deploy target, and open ports and simple passwords in compose: `docs/GOING_LIVE.md:10`, `:27`.

**Cost**

- Message photos have no smaller copies, so a 240 px picture loads the full file: backend/CLAUDE.md:106 states it.
- deploy.yml pointing at the old Amazon server: docs/GOING_LIVE.md and the profile.
