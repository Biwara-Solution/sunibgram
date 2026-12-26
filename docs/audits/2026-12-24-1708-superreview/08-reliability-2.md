# Reliability — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Probed and clean

- R1 — HTTP panics are recovered. Database outages at refresh do not sign anyone out (auth_service.go:433-441).
- R2 — SMTP has dial and send deadlines. Redis calls are limited to 1 second. Postgres has a 10 second statement limit and 30 seconds idle in a transaction. Sockets have read and write deadlines, uploads 3 minutes.
- R3 — Redis retries once behind a breaker. The browser retries reads twice and never a 4xx. The live connection waits longer each time with a random part and no upper count (frontend/lib/liveSocket.ts:52-63).
- R4 — Likes, saves, reposts, follows and hides are safe to repeat through unique keys and `ON CONFLICT`. A private chat has a unique pair key.
- R5 — Event cancellation, reports and follows notify after the commit. The post creation case is a finding.
- R6 — Event review, report answers, community requests and bans check the old state.
- R7 — Image resizing runs 4 at a time. Upload goroutines are limited by the checked file count, email by 4 workers, and each live connection by a 64-event buffer.
- R8 — The socket hub and the signed-link cache are locked. Follow counts and view counts lock rows in one order (feed_signals.go:44-46). Shared feed lists are built once per key. The browser shares one refresh between callers (refreshClient.ts:86-92).
- R9 — Each job takes an advisory lock and a period row in one transaction, so two servers never run the same period. The hung call case is a finding.
- R10 — Due account deletion removes files first and is retried. Post photo edits and event saves keep the old file until the new one is stored.
- R11 — Signed-in requests keep working without Redis (`TestAuthKeepsWorkingWhenRedisIsDown`). Signing in cannot, because sessions live there.
- R12 — Live connections close on stop and jobs stop with the server context. Compose allows 40 seconds.
- R13 — Weekly periods use fixed campus time. Code expiry, polls and 24-hour posts compare absolute times.
- Frontend optimistic updates — likes, saves and reposts run one at a time per post and undo only their own change (useThreadActions.ts:32-50). Follow undoes and then reloads. Only posts already sent are left out of a retry of a longer thread.

## Not applicable

- Webhook part of R4 — no incoming webhooks exist in the repository.
- AI provider part of R2, R3 and R11 — no model calls exist.
