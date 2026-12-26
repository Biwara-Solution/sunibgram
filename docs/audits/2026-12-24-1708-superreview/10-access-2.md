# Access — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Noted, lower value

- `GET /api/communities/:id/rules` needs no sign-in, also for private communities, and no frontend file calls it: `backend/webapi/router/community/community_routes.go:24`. Delete it.
- Sending a code answers "email already registered" or "email not found" before the send limit counts: `backend/application/usecase/verification/verification_service.go:101-119`.
- Mention search with a full email returns its owner, so any member can match emails to accounts: `backend/infrastructure/repository/follow/follow_repository.go:282-283`.
- Follower lists check privacy but not blocks, so a blocked person can page them: `backend/application/usecase/follow/follow_service.go:110-125`.
- Failed logins count per email and address, so there is no limit across many addresses: `backend/application/usecase/auth/auth_service.go:343-347`.
- Every limiter lets requests through when Redis is down: `backend/infrastructure/ratelimit/rate_limiter.go:43-51`.
- Views and profile visits are recorded for posts the viewer may not see: `backend/infrastructure/repository/thread/feed_signals.go:22-37`, `70-79`.
- Reports accept any post id, so the answer reveals whether a hidden post exists: `backend/application/usecase/report/report_service.go:59-63`.
- Comments of blocked people still show in community events: `backend/infrastructure/repository/community_event/community_event_repository.go:133-144`.
- Chat membership is cached, and an error while clearing it is ignored: `backend/infrastructure/repository/chat_room/chat_room_repository.go:251-268`, `327-330`.
- Tokens are signed without an issuer and accepted without one: `backend/webapi/middleware/auth_middleware.go:146`, `backend/application/usecase/auth/auth_service.go:476-485`.
- The backend container runs as root: `backend/Dockerfile:12-22`. The frontend image does not.
- Drafts stay in the browser after sign-out, including a quoted post, which matters on shared campus computers: `frontend/lib/drafts.ts:33-35`, `frontend/hooks/useLogout.ts:14-22`.

## Probed and clean

- T1: post lists, own feeds, saved posts, quotes, explore, suggestions and Activity apply privacy, blocks and leaving accounts. The exception is the first finding.
- T2: ownership is checked for posts, media, collections, feeds, events, insights, notifications and leaderboard snapshots. The exceptions are the findings above.
- T3: apart from profile and rules, the routes without sign-in are auth, codes, faculties, campuses and trend report reasons, which sign-up or public lists need.
- T4: the only hand-made mirror is `roleName === 'admin'` (`frontend/components/admin/Frame.tsx:111`). The server checks the role itself.
- T6: SQL values stay out of the log (`backend/infrastructure/config/db.go:22-26`). Email, birthday and gender appear only to the owner and admins.
- T7: no env, key or credential file is tracked, and none was ever added in history by file name. Seeders read passwords from the environment. Codes are hashed, and message text is encrypted.
- T8: upload sizes, extensions and document types are checked. The server fetches no address that a user supplies, so SSRF does not apply.
- T9: register, login, codes, password reset, writes and the live socket have limits.
- T10: all admin routes, role changes, cache clearing, schema view and email sending require the admin role.
- T11 (API side): CORS refuses `*`, the API uses bearer tokens, and the session cookie is `httpOnly`, `Lax`, and `Secure` in production.
- T12: SQL is parameterised and search wildcards are escaped. The only raw HTML is a fixed theme script (`frontend/app/layout.tsx:15-21`). Login email text is escaped. No redirect follows an address from the URL.

## Not applicable

- None. All twelve probes apply.
