# Scalability — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Noted, lower value

- S7: the default of 40 connections allows two servers. A third, or an overlap during a new version, reaches 120 of 100. GOING_LIVE.md:11 warns about it, but nothing checks it. backend/infrastructure/config/db.go:29-36
- S6: at most 8 notices are written at once, but the goroutines waiting behind them have no limit, and a restart loses them. backend/application/helper/notification_helper.go:25-39
- S3: a person may open 30 live connections a minute, and nothing limits how many stay open. backend/webapi/socket/socket.go:26, backend/infrastructure/socket/hub.go:62-79
- S4: each typing event reads the members from the write database and checks blocks again, up to 4 times a second per connection. backend/webapi/socket/socket.go:101-127, backend/application/usecase/chat_room/chat_room_service.go:297-306
- S4: every live event goes to every server through one channel, which decodes it even when no recipient is connected there. Fine at 1,000 people. backend/infrastructure/socket/hub.go:51-57
- S4: up to 5 columns ask for new posts every 1 or 3 minutes each. The three-minute feed check and these polls are the only regular polling I found. frontend/components/columns/ColumnPosts.tsx:117-132, frontend/stores/columnsStore.ts:17
- S10: the hourly archive job updates all due posts in one statement with the 10-second limit. A very large first run would fail and retry every minute. backend/infrastructure/repository/thread/archive.go:45-54, backend/infrastructure/config/db.go:19
- S10: old `post_seen` rows are found through a BRIN index on a column that updates change, so each part may read much of the table. Plausible; an `EXPLAIN` at about 15 million rows would settle it. backend/infrastructure/migration/sql/0005_feed_signals.sql:14, backend/infrastructure/scheduler/jobs.go:37-47
- S6: the mail provider's daily limit may stop sign-up on opening day, since login alerts use the same account. A refusal with code 500 or higher drops the email at once. Check the limit of the chosen account. backend/application/usecase/email/email_service.go:73-77

## Probed and clean

- S1: sessions, sign-in limits, write limits and live events go through Redis. `singleflight` only joins equal work on one server. `Numbers` is a log for each server. The photo link map is the one exception, filed above.
- S2: every timed job takes a database lock and a row in `job_runs`. The email workers take each email once with `BLPop`. Migrations wait on one database lock.
- S3: post, chat, search, notice, admin and follow lists cap at 100. Sharing caps at 20 people, groups at 100, view reports at 50 posts, bodies at 1 MB and uploads at 25 MB. The event invitees are the exception.
- S5: `post_seen` (30 days), verification codes (7 days after expiry), `job_runs` (one row per job) and container logs (5 files of 10 MB) are bounded. `post_views` holds totals that the Privacy page says stay.
- S6: a slow live connection is closed at 64 waiting events. go-redis 9.19.0 holds 100 messages per subscription and drops after a minute (pubsub.go:668-669 in the module cache).
- S7: Redis uses at most 50 pooled connections per server plus one subscription. I did not check the limit of a managed Redis.
- S9: writes are limited to 240 a minute per person, chat uploads are capped, and photo resizing runs 4 at a time.
- S10: the For You pool has fixed limits for each source, and shared sources are read once every 15 seconds.

## Not applicable

- S6, replication slots and webhook logs: the app has neither.
- S9, tenants in the usual sense: there is one university. I read the probe as one student or community slowing the others.
