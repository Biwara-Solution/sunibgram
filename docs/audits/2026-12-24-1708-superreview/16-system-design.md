# System design — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Summary

5 findings after merging doubles: 2 high, 2 medium, 1 low.

## Findings

### Y-01 — Sign-in sessions exist only in the cache, so a password reset can succeed without signing anyone out

- **Severity:** high · **Effort:** M · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `Y4:backend/application/usecase/auth/auth_service.go:AuthService.revokeSessions`
- Probe: Y4 (also Y2, Y7)
- Anchor: `AuthService.revokeSessions`, `AuthService.openSession`; new table `sessions`
- Evidence:
  - `backend/application/usecase/auth/auth_service.go:323-334`: returns silently when Redis does not answer, and ignores each failed `Delete`.
  - `auth_service.go:267-273` and `:313-319`: the password is saved in Postgres, then success is returned whatever happened to the sessions.
  - `backend/application/usecase/auth/delete_account.go:34-38`: same order for account deletion.
  - `auth_service.go:385-388`: a failed `SAdd` is ignored, so that session is never in the set that revocation reads.
  - `backend/infrastructure/cache/breaker.go:21-43`: ten failures block every Redis call for 3 seconds.
  - `auth_service.go:425-447`: any session key that survives renews itself for another 7 days.
- Cost:
  - Resetting the password is the app's only answer to a stolen session (`email_service.go:102-106`). If Redis fails at that moment, the person reads "password reset successfully" and the thief stays signed in, for as long as they keep visiting.
  - Losing Redis data signs everybody out.
  - No new sign-in works while Redis is down.
- Fix:
  - Add a Postgres table `sessions(sid_hash, user_id, expires_at, revoked_at)`.
  - Write and revoke sessions in the same transaction as the password or `delete_after` change.
  - Keep `session:&lt;sid&gt;` in Redis as a short-lived copy. Make refresh read Postgres, so a missed cache delete ends with the access token (1 hour at most).
  - Expand first: write both, read Postgres with Redis as fallback for 7 days, then drop the fallback.
- Guard: a test beside `outage_test.go` that changes the password with Redis closed, then expects `RefreshToken` on the old sid to return `ErrSessionRevoked`.
- **Also seen by:** operability, reliability.

### Y-02 — Every sign-up depends on one mailbox, shared with optional sign-in alerts

- **Severity:** high · **Effort:** M · **Confidence:** plausible · **Kind:** debt · **Status:** new
- **Fingerprint:** `Y6:backend/application/usecase/email/email_service.go:EmailService.QueueMail`
- Probe: Y6 (also Y7)
- Anchor: `EmailService.QueueMail`, `emailQueueKey`, `AuthService.sendLoginAlert`
- Evidence:
  - `backend/application/usecase/email/email_service.go:19`, `:48-50`: one queue for all mail.
  - `email_service.go:73-77`: a 5xx reply drops the mail at once, with only a log line.
  - `backend/application/usecase/auth/auth_service.go:377`: every login queues an alert.
  - `auth_service.go:159-161`: registration needs a code.
  - `backend/infrastructure/email/smtp_client.go:36-42`, `:121`: one account and one sender.
  - `backend/cmd/bootstrap/external.go:17`: four workers.
  - `docs/GOING_LIVE.md:60`: emails go through Google.
- Cost:
  - This is probably the first part to reach its ceiling. Each new student needs at least one code, so 1,000 sign-ups on launch day need 1,000 mails from one account, plus one for every login.
  - If the account hits a daily limit, sign-up and password reset both stop. The screen still says the code was sent, because `SendCode` only queues it.
  - A burst of alerts also delays codes that expire after 10 minutes.
- Fix:
  - Use a transactional mail provider with a known quota, over the same SMTP settings.
  - Give codes their own queue, read first: `BLPOP` accepts several keys in priority order.
  - Send the sign-in alert only for a device not seen before, or drop it when the queue is long.
  - Treat a quota refusal as retryable and log it clearly.
- Guard: a test that queues 100 alerts and then one code, and expects the code first.
- Settle: check the account type and its daily sending limit in Google's current documentation, and the SMTP code returned over quota.

### Y-03 — The going-live guide never says how the public address is split between the two servers

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `Y12:docs/going_live.md:docs/GOING_LIVE.md`
- Probe: Y12
- Anchor: `docs/GOING_LIVE.md` section 2
- Evidence:
  - `docs/GOING_LIVE.md:25`: API, socket and site all use "the public address", with no routing given.
  - `frontend/next.config.ts:19-26`: Next forwards only `/api/*`.
  - `frontend/lib/liveSocket.ts:12`, `:38`: the browser connects to `/ws` on the public address.
  - `frontend/app/auth/refresh/route.ts:36`: `/auth/*` must reach Next, not the backend.
  - `docs/GOING_LIVE.md:57`: the launch check covers health, email and visitor address, not the socket.
  - `.github/workflows/deploy.yml`, step "SSM run deploy.sh": the real setup is in another repository, `/opt/sunibgram-infra`.
- Cost:
  - The project is moving to a new server. A proxy that sends everything to Next gives a site that looks healthy, because `/api` works through the rewrite.
  - Live messages, typing and notices would not arrive, and every open tab would keep reconnecting.
  - `REDIS_ADDR` and what Redis must keep are missing from the settings table too.
- Fix: add a short section with a diagram and three routes: `/api/*` and `/ws` to the backend (with upgrade headers and an idle timeout above the 25-second ping), everything else to Next. Add `REDIS_*`, the `volatile-ttl` policy and saving to disk. Add "a message arrives live on a second phone" to the checks.
- Guard: that launch check, or a small script that opens `/ws` and expects 401 rather than 404.
- **Also seen by:** infrastructure.

### Y-04 — The error contract between server and app is English sentences

- **Severity:** medium · **Effort:** L · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `Y8:backend/webapi/controller/_shared/ctrl_helpers.go:ctrlshared.HandleServiceError`
- Probe: Y8
- Anchor: `ctrlshared.HandleServiceError`, `TEXTS` in `errorText.ts`
- Evidence:
  - `backend/webapi/controller/_shared/ctrl_helpers.go:85-101`: the HTTP status is chosen by searching the message text.
  - `frontend/lib/errorText.ts:5-62`, `:70`: the app looks up the exact sentence.
  - `frontend/lib/errorText.ts:45-47`: three join-request sentences that no Go file contains any more.
- Cost:
  - Rewording a server message can change its status and removes the helpful text on screen, with no failing check.
  - It has already happened: three entries are dead, so an admin whose colleague answered a join request first gets only the general failure text.
- Fix: add a small typed error in the domain with `code` and `kind` (forbidden, not found, limited, invalid). Return `code` beside `message`. Move the frontend map to codes one feature at a time, keeping the sentence as fallback until done.
- Guard: a Go test that reads the keys of `errorText.ts` and fails when one is not produced by the backend. It works on today's sentences as well.

### Y-05 — Reads and writes are split for a replica that cannot be configured

- **Severity:** low · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `Y5:backend/infrastructure/config/db.go:config.newPostgres`
- Probe: Y5
- Anchor: `config.newPostgres`, constructors taking `writeDB, readDB`
- Evidence:
  - `backend/infrastructure/config/db.go:45-60`: both pools read the same `DB_HOST`.
  - `backend/cmd/bootstrap/database.go:21-26`: the two handles.
  - `backend/infrastructure/repository/verification/verification_repository.go:22-46`: a code is saved through one and checked through the other.
  - `backend/infrastructure/repository/chat_room/chat_room_repository.go:213-219`: a block check on the read handle.
- Cost:
  - 44 repository files carry two handles for no present gain, and every new query must pick one.
  - Attaching a replica later would be unsafe: codes and blocks would be read from a copy that lags.
  - The one real benefit is that slow reads cannot use up the write connections.
- Fix: keep the two pools as that safeguard and say so in `backend/CLAUDE.md`. Do not add a replica at this load. If one is ever needed, first move sign-in, code, block and membership reads to `writeDB`.
- Guard: none needed until a replica is planned.

## Noted, lower value

- Y4 · `backend/infrastructure/repository/chat_room/chat_room_repository.go:251-268`: group membership is an access decision kept in Redis for 5 minutes. A failed cache delete leaves a removed member able to read.
- Y4 · `backend/application/usecase/auth/delete_account.go:55-61`: the "account deleted" email, which a comment says the law asks for, is queued after the row is gone. If queueing fails, the address is lost.
- Y7 · `backend/webapi/middleware/auth_middleware.go:59-66`: a revoked token works while Redis is down, for up to an hour. The comment accepts this.
- Y11 · `backend/webapi/middleware/auth_middleware.go:116-119`: the admin role comes from the token, so a role removed in the database lasts until the token is renewed.
- Y11 · `frontend/app/auth/set-session/route.ts:16-24`: has no origin check, so another site may be able to sign a visitor into its own account. For Access to test.
- Y1 · `backend/application/usecase/auth/auth_service.go:35-36`, `email/email_service.go:14-15`, `verification/verification_service.go:23-24`: application code imports infrastructure, against architecture rule 4. No import check holds the rule.
- Y5 · `backend/webapi/router/trending_user/trending_user_routes.go:8`: the hidden leaderboard's heavy query can still be called by any signed-in student. `trending_user_repository.go:71-72` records its cost.
- Y12 · `docs/about_technical_implementation.md:1-5`: despite its name, a plan for the About page. `frontend/README.md` is the generated Next.js text.

## Probed and clean

- Y1: two deployables for one developer. Of the last 400 commits that `git log` returned, 101 touched both parts, 110 only the backend and 97 only the frontend.
- Y2: one backend owns every table, migration, bucket and Redis key. The frontend has no database access. Migrations take a lock (`migration.go:46`).
- Y3: usual path is browser, backend, then Postgres and Redis. Email and notices run after the answer (`notification_helper.go:27-40`). Uploads wait for COS because the answer needs the file name. No call cycles between parts.
- Y5, For You: small bounded sources, shared lists read once per 15 seconds, order kept for the visit (`for_you.go:63-160`, `:269-295`). No search engine or separate read model is needed.
- Y6, sockets and jobs: the hub reaches other servers through one Redis channel (`hub.go:99-105`). Jobs run on one server at a time through a database lock (`scheduler.go:59-61`).
- Y9: the new-post count polls every 3 minutes, about 6 requests a second for 1,000 people (`useFeedNewCount.ts:7`). Chat and notices are pushed. Missed events are reloaded on reconnect (`useLiveEvents.ts:54-60`).

## Not applicable

- Y10: one university and one tenant. Private accounts and communities are access rules, which belong to Access.
- Y8, public API and mobile client: neither exists. The web app is the only consumer.
