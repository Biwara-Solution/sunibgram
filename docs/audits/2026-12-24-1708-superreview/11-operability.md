# Operability — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Summary

8 findings after merging doubles: 2 high, 6 medium.

## Findings

### O-01 — Nobody is told when the site, a job or email stops

- **Severity:** high · **Effort:** S · **Confidence:** plausible · **Kind:** debt · **Status:** new
- **Fingerprint:** `O8:docs/going_live.md:docs/GOING_LIVE.md`
- Anchor: `docs/GOING_LIVE.md` step 4; `Numbers.Log`; `scheduler.Start`
- Evidence: `docs/GOING_LIVE.md:52-60`; `backend/webapi/middleware/numbers.go:88-89`, `:104-106`; `backend/infrastructure/scheduler/scheduler.go:38-40`; `backend/cmd/bootstrap/server.go:85-88`, `:92-101`; `backend/infrastructure/migration/sql/0006_job_runs.sql:2-5`
- Cost: All signals are lines in a container log that somebody must open. No record names a monitor, an alert or a person.
  - `/health` answers 200 with `"cache":"down"`, although sign-in, renewal and codes then fail.
  - The minute line is absent when there are no requests, so a dead site and a quiet night look the same.
  - It omits email queue length, given-up emails, live connections and job age. `job_runs` is written and never read by code.
  - Scenario: account deletion fails hourly for weeks and the 30-day promise is broken unseen.
- Fix: Add a go-live step: an outside check on `/health` that alerts on non-200 and on `cache: down`, plus an alert on "job failed" and email errors. Add queue length and the oldest job age to the minute line. State objectives: feed 95% under 200 ms, code email within a minute.
- Guard: A go-live checklist item: stop Redis once and confirm a message reaches the owner.
- Settle: Ask the owner whether monitoring exists outside the repository.
- **Also seen by:** cost.

### O-02 — One SMTP refusal throws away every email, with no way to resend

- **Severity:** high · **Effort:** M · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `O7:backend/application/usecase/email/email_service.go:EmailService.StartWorker`
- Anchor: `EmailService.StartWorker`
- Evidence: `backend/application/usecase/email/email_service.go:70-77`; `backend/infrastructure/email/smtp_client.go:68-70`; `docs/GOING_LIVE.md:60`
- Cost: Any reply code of 500 or more counts as "refused" and drops the email on the first try. That includes a login refusal: Go's `net/smtp` `Auth` returns `*textproto.Error` with the server's code (`net/smtp/smtp.go:219`), and the `%w` wrap keeps it.
  - Scenario: the mailbox password is revoked. Every signup code, reset code and legally required "account deleted" email is lost at once, while the app answers success.
  - Other errors get 5 tries, with pauses of 2 to 16 seconds. An outage of a few minutes loses mail too.
  - The log line names neither the kind of email nor an id, so nobody can tell what to resend.
- Fix: Treat only a refused recipient (`RCPT TO`) as final. Keep connection and login failures in the queue with a longer pause. Move given-up emails to a `email:failed` list with kind and time, and document one command that puts them back. Codes older than 10 minutes can be dropped.
- Guard: Worker test with a fake SMTP server that answers 535, then accepts. The email must arrive.
- **Also seen by:** events.

### O-03 — A panic is answered with its own text and never logged

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `O2:backend/cmd/bootstrap/server.go:NewServer`
- Anchor: `NewServer`
- Evidence: `backend/cmd/bootstrap/server.go:25-31`, `:36`; `backend/webapi/middleware/numbers.go:36-45`
- Cost: `recover.New()` runs with `EnableStackTrace: false` (Fiber v2.52.6 `middleware/recover/config.go:26-30`), so it logs nothing. No `ErrorHandler` is set, so Fiber sends `err.Error()` to the client (`app.go:479-487`).
  - Scenario: a nil pointer on one profile gives that person a 500 every time. The log shows only "1 failed", without route or stack. The client receives the raw runtime error.
- Fix: Enable the stack trace with a handler that logs method, route and stack. Set an `ErrorHandler` that keeps `*fiber.Error` and answers everything else as "internal error".
- Guard: Test with a route that panics: the body has no panic text and the log has the stack.

### O-04 — Several settings fail late or silently, and `PORT` is documented nowhere

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `O6:backend/cmd/bootstrap/server.go:Serve`
- Anchor: `Serve`, `NewSMTPClient`, `ChatMasterKeyFromEnv`, `proxyNetworks`
- Evidence: `backend/cmd/bootstrap/server.go:162`; `docs/GOING_LIVE.md:7-19`; `CLAUDE.md:79-92`; `backend/infrastructure/email/smtp_client.go:36-43`; `backend/application/usecase/chat/chat_service.go:253-256`; `backend/webapi/controller/_shared/ctrl_helpers.go:69-83`; `backend/webapi/middleware/client_ip.go:14-21`
- Cost:
  - `PORT` missing: the server listens on ":" and Go picks a random port (`net/dial.go:886-887`). Following GOING_LIVE exactly gives an unhealthy container with no reason in an error.
  - `SMTP_*` missing: the server starts, and no code ever arrives.
  - `CHAT_MASTER_KEY` missing or malformed: the first message fails with a 400 that carries the setting's name, and nothing is logged.
  - A typo in `TRUSTED_PROXIES` is skipped, so everybody shares one address for the limits.
- Fix: One boot check that names each missing or invalid setting and its effect, as `COS_*` already has (`backend/infrastructure/storage/cos_client.go:66-72`). Default `PORT` to 8080 and add it to both tables.
- Guard: Table test of the boot check, one missing setting per case.
- **Also seen by:** infrastructure.

### O-05 — A crash in the frontend is invisible to the operator and takes the whole page

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `O2:frontend/app/layout.tsx:frontend/app/layout.tsx`
- Anchor: `frontend/app/layout.tsx` (no `error.tsx` or `global-error.tsx` exists in `frontend/app`)
- Evidence: `frontend/app/layout.tsx:183-196`; `frontend/components/Providers.tsx:41-62`; `frontend/app/auth/refresh/route.ts:35-38`, `:65-78`
- Cost: A render error replaces the entire app with Next's built-in "This page couldn't load" (Next 16.2.6 `builtin/global-error.js`). Nothing is sent to the server.
  - Scenario: a release breaks one kind of post in Safari. Every feed that contains it fails, and the owner learns it only from complaints.
  - The website server also logs nothing when session renewal gets a bad answer or `API_URL` is missing.
- Fix: Add `app/error.tsx` and `app/global-error.tsx` with a retry, and send message, route and build id to a small rate-limited backend endpoint. Log the three silent branches in the refresh route.
- Guard: Lint or CI check that both files exist; one test that a throwing post leaves the frame standing.

### O-06 — The restore is not written down, and the photo buckets have no backup

- **Severity:** medium · **Effort:** S · **Confidence:** plausible · **Kind:** debt · **Status:** new
- **Fingerprint:** `O5:docs/going_live.md:docs/GOING_LIVE.md`
- Anchor: `docs/GOING_LIVE.md` step 4
- Evidence: `docs/GOING_LIVE.md:58-59`, `:13`, `:29-37`
- Cost: The document asks for a daily copy and one test restore, but gives no command, place, order or acceptable loss. It says nothing about copies or versions of the two COS buckets, which are the only place photos, message files and event documents exist.
  - Scenario: a wrong delete or a leaked storage key empties a bucket, and it cannot be brought back. During a database loss, the owner works out the restore under pressure.
- Fix: Write a one-page restore: where the copy is, the commands, starting with the same `CHAT_MASTER_KEY`, and what to check. Turn on bucket versioning with a 30-day limit, matching the promise about copies.
- Guard: A dated line in GOING_LIVE after each practice restore.
- Settle: Check in the Tencent console whether versioning or replication is on.

### O-07 — Records of who deleted an event or community can go missing unnoticed

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `O3:backend/application/usecase/event/event_service.go:EventService.Delete`
- Anchor: `EventService.Delete`, `CommunityService.Delete`
- Evidence: `backend/application/usecase/event/event_service.go:176-184`; `backend/application/usecase/community/community_service.go:248-256`; `backend/webapi/controller/event/event_controller.go:136`; `docker-compose.yml:61-65`; `backend/webapi/router/admin/admin routes:23-35` (the one file in that folder); `backend/webapi/controller/role/role_controller.go:63-93`
- Cost: The record is saved after the delete, outside its transaction, and its error is discarded. For communities no log line exists either. Changes to roles and clearing the cache leave no record of the admin at all.
  - Scenario: a community of 2,000 disappears, the record failed on a timeout, and nobody can say who did it.
- Fix: Write the row in the delete transaction, so both happen or neither. Log one AUDIT line for role, category, faculty and cache actions.
- Guard: Test that a failing audit insert leaves the community in place.

### O-08 — A log line cannot be tied to a request or a person

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `O2:backend/webapi/controller/_shared/ctrl_helpers.go:safeErrorMessage`
- Anchor: `safeErrorMessage`, `queryLogger`
- Evidence: `backend/webapi/controller/_shared/ctrl_helpers.go:72`, `:78`; `backend/infrastructure/config/db.go:22-27`; `backend/application/helper/notification_helper.go:33-37`; `frontend/lib/errorText.ts:65-71`
- Cost: Internal errors log method, path and text only. Slow or failed queries log a source line, without the route. Background notices log no kind, sender or post.
  - Scenario: a student reports "Something went wrong" at 14:30. With many people online, no line can be matched to them, and the screen shows no reference to quote.
- Fix: Add a request id middleware, return it in a header, and log it with user id and route template in `safeErrorMessage`. Pass the request context to queries and read the id in the GORM logger. Log kind and reference id for notices.
- Guard: Test that a 500 response header and its log line carry the same id.

## Noted, lower value

- `backend/application/helper/notification_helper.go:27-39`, `backend/cmd/main.go:29-32`: background notices are not awaited at shutdown, so "event cancelled" or "post removed" notices are lost in a deploy.
- `backend/cmd/main.go:29-32`, `backend/webapi/middleware/uploads.go:15`: an upload may take 3 minutes, but shutdown waits 20 seconds. The timeout then reaches `log.Fatal`, which skips the wait for emails being sent.
- `backend/infrastructure/scheduler/scheduler.go:34-47`: no `recover` and no time limit. A panicking job stops the server; a hung storage call stops that job silently.
- `backend/webapi/controller/auth/auth_controller.go:262`, `backend/webapi/controller/cache/cache_controller.go:20`, `backend/webapi/controller/email/email_controller.go:44`: 500 without a log for Redis errors. Similar branches for database errors are logged by GORM, without the route.
- `backend/infrastructure/ratelimit/rate_limiter.go:49-51`, `:67-69`: limits switch off without a log when Redis fails.
- `backend/infrastructure/socket/hub.go:53-55`: an unreadable message from another server is dropped without a log.
- `backend/webapi/middleware/numbers.go:88-89`: speed is one number for all routes, so a slow feed hides behind fast calls. Failures are not split by route.
- `backend/application/usecase/auth/auth_service.go:40-54`: an invalid token duration silently becomes the default.
- `backend/infrastructure/migration/migrate.go:26-30`: migrations run at start and nothing says how to drop a column in two releases. 0004, 0010-0012, 0015, 0016 and 0018 drop columns or tables. Harmless on an empty database, harmful from the first release after launch.
- `docker-compose.yml:67-79`: the website has no active container definition, health check or log limit here.
- `backend/webapi/controller/user_profile/user_profile_controller.go:217`: a panic in the avatar broadcast is swallowed without a log.
- `backend/infrastructure/scheduler/scheduler.go:59-62`: running a job again means editing `job_runs` by hand; this is not documented.

## Probed and clean

- O1, partly: requests, failures, speed, cache hits and connections are counted (`backend/webapi/middleware/numbers.go`, `backend/cmd/bootstrap/server.go:92-101`). The gaps are in finding 3.
- O2, personal data: query values are left out (`backend/infrastructure/config/db.go:21-27`), the database password is redacted, and IP addresses in AUDIT lines are disclosed on the Privacy page (`:50-53`). The exception is the session id.
- O3, reports and event reviews: `closed_by`/`closed_at` and `event_reviews.admin_id` keep the admin (`backend/infrastructure/migration/sql/0017_admin.sql:3-7`, `0024_delete_account.sql:5-8`).
- O4: `/health` fails only for the database and does not restart a server for a Redis outage (`backend/cmd/bootstrap/server.go:75-90`).
- O7, cache: the admin button clears it and is safe to repeat. The code uses `ClearExcept`.
- O8, live connection: the client reconnects and reloads what it missed (`frontend/lib/liveSocket.ts:161-182`).
- O9, accounts: the deletion job retries files and also removes codes and action records (`backend/application/usecase/auth/delete_account.go:48-79`, `backend/infrastructure/repository/user/account_deletion.go:138-141`), apart from files orphaned by finding 1.
- Rule "one ticker for jobs": the only other backend tickers are the minute log line and the socket ping.
- Shutdown basics: stop signal handled, live connections closed, idle connections closed by fasthttp v1.56.0 (`server.go:1918`), 40 s grace above the 20 s wait.

## Not applicable

- None. Every probe O1 to O11 has a subject here. For O10, no running version exists yet, so only the missing rule is noted.
