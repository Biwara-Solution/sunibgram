# Cost — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Summary

7 findings after merging doubles: 2 high, 2 medium, 3 low.

## Findings

### M-01 — Nothing limits how much email a caller can make the server send

- **Severity:** high · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `M6:backend/application/usecase/verification/verification_service.go:VerificationService.SendCode`
- Probe: M6
- Anchor: `VerificationService.SendCode`, `AuthService.Login`
- Evidence: backend/application/usecase/verification/verification_service.go:88, :116-119; backend/webapi/router/verification/verification_routes.go:15-18; backend/application/usecase/auth/auth_service.go:342-378; backend/webapi/router/auth/auth_routes.go:15-19; backend/application/usecase/email/email_service.go:52-88
- Cost:
  - `/verification/send` needs no sign-in. The limit of 3 per 10 minutes is per address and type, and any invented `@binus.ac.id` address passes the domain check. One IP can queue up to 1,000 emails per 10 minutes.
  - Every successful login sends an alert email. Only failed logins count toward the login limit, so one account can queue up to 3,000 emails per 5 minutes from one IP (bcrypt slows this).
  - All mail goes through one SMTP account and one sequential queue per server. A flood also delays or blocks the codes that real students need to register.
- Complexity: emails sent = O(requests), up to 1,000 per 10 minutes per IP on `/send` → O(1) per address per day, plus a fixed global ceiling
- Fix: Add a global limit on queued mail per hour and per day, and a much lower per-IP limit on `/send`, sized for campus NAT. Send the login alert only for a new device or IP, or at most once per account per few hours. Reuse `ratelimit.New`.
- Guard: a test that logs in 20 times and expects one alert, and a test that sends codes to many addresses and expects the global limit to refuse.

### M-02 — One account can upload gigabytes a minute, with no storage quota

- **Severity:** high · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `M6:backend/webapi/middleware/auth_middleware.go:writeLimiter`
- Probe: M6 (also M5)
- Anchor: `writeLimiter` in `middleware.Init`, `middleware.Uploads`
- Evidence: backend/webapi/middleware/auth_middleware.go:35, :69-74; backend/webapi/middleware/uploads.go:11-34; backend/domain/model/media/media.go:16-20; backend/application/usecase/storage/storage_service.go:76-82; backend/infrastructure/ratelimit/rate_limiter.go:46-51
- Cost:
  - The only limit is 240 writes a minute, and an upload counts the same as a like. At 25 MB per request, the allowed ceiling is about 6 GB a minute per account; the server's bandwidth is the real brake.
  - A post with 4 photos makes up to 16 PUT requests (4 originals and 12 copies).
  - The limiter lets everything through when Redis is down.
- Complexity: bytes stored = O(uploads), 240 × 25 MB per minute per account → O(1) per account per day with a byte quota
- Fix: Add a second limiter for multipart requests, counting requests and bytes per person per hour and per day. Put it after `Auth`, because `Uploads` runs before sign-in is known.
- Guard: a middleware test that the upload limit refuses while normal writes still pass.

### M-03 — Changing a group photo, or deleting the group, never deletes the old photo

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `M5:backend/application/usecase/chat_room/chat_room_service.go:ChatRoomService.UpdateGroup`
- Probe: M5
- Anchor: `ChatRoomService.UpdateGroup`, `ChatRoomService.DeleteGroup`
- Evidence: backend/application/usecase/chat_room/chat_room_service.go:190-200, :279-293; backend/infrastructure/repository/chat_room/chat_room_repository.go:335-346, :352-359; backend/application/usecase/storage/small_copies.go:25
- Cost: Any member can change the photo. Each change overwrites the only record of the old address, so up to 3 public objects are lost for good. `DeleteGroup` collects only message files. A failed update also leaves the new upload behind.
- Complexity: orphan objects = O(photo changes), unbounded → 0
- Fix: Take the object name from the old `avatar_url`, as `StoredFiles` does with `substring(avatar_url FROM 'group-avatar/.*$')`. Delete it after a successful update, and in `DeleteGroup`.
- Guard: a test that changes the photo twice, deletes the group, and expects no object left.

### M-04 — The going-live guide puts all photo traffic on the bucket, with no CDN and no hotlink rule

- **Severity:** medium · **Effort:** S · **Confidence:** plausible · **Kind:** debt · **Status:** new
- **Fingerprint:** `M4:docs/going_live.md:docs/GOING_LIVE.md step 3`
- Probe: M4
- Anchor: docs/GOING_LIVE.md step 3
- Evidence: docs/GOING_LIVE.md:33-36; backend/infrastructure/storage/cos_client.go:97-99; frontend/components/post/PostMedia.tsx:10-30; backend/domain/model/media/media.go:18
- Cost: The setting is called `COS_CDN_BASE_URL`, but the guide only asks for a custom domain on a public-read bucket. Every photo and every feed video (up to 5 MB, played automatically) then leaves from the bucket. Any other site can embed the files at this product's cost.
- Complexity: origin bytes = O(views) → O(distinct files) at the origin
- Fix: Add a step to the guide: point the media domain at a CDN in front of the bucket, and set a referer allow list and a traffic cap.
- Guard: a check line in step 4 of the guide: the second request for a photo is answered by the CDN.
- Settle: whether the media domain is set up as a CDN domain in the Tencent console. Prices were not read (no network).

### M-05 — Opening the GIF tab again reloads every page already scrolled

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `M6:frontend/components/chat/gifpicker.tsx:GifPicker`
- Probe: M6
- Anchor: `GifPicker` `useInfiniteQuery`
- Evidence: frontend/components/chat/GifPicker.tsx:58-65; frontend/components/compose/EmojiPanel.tsx:33-35; frontend/components/Providers.tsx:45-52; frontend/node_modules/@tanstack/query-core/src/infiniteQueryBehavior.ts:94-107
- Cost: No `staleTime` is set, so the result is old at once. Switching between Emoji and GIF mounts the picker again, and the library asks for all loaded pages one by one. All students share one KLIPY key, and the code notes that KLIPY refuses a key "used too often".
- Complexity: O(p) KLIPY calls per opening, p = pages scrolled → 0 within the stale time
- Fix: Add `staleTime: 10 * 60_000` to this query.
- Guard: none worth a test (the frontend has no tests).

### M-06 — The weekly leaderboard job saves a row per active student for a page nobody can open

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `M2:backend/cmd/bootstrap/database.go:scheduler.Leaderboard`
- Probe: M2 (also M5)
- Anchor: `scheduler.Leaderboard`
- Evidence: backend/cmd/bootstrap/database.go:43; backend/infrastructure/scheduler/leaderboard.go:19-41; backend/infrastructure/repository/trending_user/trending_user_repository.go:71-72, :360-367; frontend/next.config.ts:14
- Cost: At 10,000 active students this is up to 10,000 rows a week, about 520,000 a year, never deleted. It also reads all likes, saves and posts of the week. Hiding the page is a recorded choice; running its job is not mentioned.
- Complexity: rows = O(active students × weeks), unbounded → 0 while hidden
- Fix: Take the job out of `StartJobs` until the page returns, or keep a fixed number of weeks. If the history is wanted for the return, record that instead.
- Guard: none needed.

### M-07 — Nothing finds or expires files that no row points at

- **Severity:** low · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `M5:backend/cmd/bootstrap/database.go:scheduler.StartJobs`
- Probe: M5
- Anchor: `scheduler.StartJobs`, COS buckets
- Evidence: backend/cmd/bootstrap/database.go:35-45; docs/GOING_LIVE.md:33-36; backend/application/usecase/thread_media/thread_media_service.go:133-135; backend/application/usecase/community/community_service.go:227, :252
- Cost: A failed storage delete is only logged, or ignored with `_ =`. No job tries again. The key in the guide allows Put, Get and Delete but not listing, so the server could not compare the bucket with the database.
- Complexity: orphans = O(failed deletes), unbounded → bounded by the retry period
- Fix: After the delete paths are fixed, save names that failed to delete in a small table and retry them in an hourly job. No bucket listing is needed.
- Guard: a test that a failed delete is tried again.

## Noted, lower value

- M5: a failed feedback upload leaves the files that did succeed, and a failed `SaveAll` leaves all of them: backend/application/usecase/feedback_media/feedback_media_service.go:47-49, :100-104
- M5: a community whose creation fails after the upload keeps its banner: backend/application/usecase/community/community_service.go:100-127
- M5: a failed banner upload at registration leaves the avatar already uploaded: backend/application/usecase/auth/auth_service.go:205-216
- M5: `notifications` has no retention. Conflict rules limit repeats, so it grows with real activity: backend/infrastructure/repository/notification/notification_repository.go:41-54
- M4: signed links are remembered per process, so a restart or a second server gives new links and browsers download message files again: backend/infrastructure/storage/cos_client.go:112-140
- M4: profile banners get no smaller copies: backend/application/usecase/storage/small_copies.go:23-31
- M4: `MediaGrid` loads video metadata for every video in the grid at once: frontend/components/shared/MediaGrid.tsx:22
- M7: the path filter in deploy.yml never skips anything, because the only trigger is `workflow_dispatch` and both conditions accept it: .github/workflows/deploy.yml:42, :72
- M5: the website image runs on full `node:20`, not a slim one, so every stored and pulled image is larger: frontend/Dockerfile:27

## Probed and clean

- M1: compose sets Postgres shared buffers (512 MB default) and Redis at 512 MB, with no replicas or reserved limits (docker-compose.yml:6, :25). The live server size is outside the repository.
- M2, other jobs: the minute score job skips unchanged rows, and the hourly jobs do small deletes (backend/infrastructure/scheduler/jobs.go:15-61).
- M3: no line per request, one summary line a minute, only slow queries logged and without values, container log capped at 5 × 10 MB (backend/webapi/middleware/numbers.go:95-108; backend/infrastructure/config/db.go:22-27; docker-compose.yml:61-65).
- M5, tables: `post_seen` is deleted after 30 days and codes after a week (jobs.go:37-61). `post_views` holds daily totals and is kept on purpose (0022_insights.sql:1-2).
- M5, deletes that work: account deletion removes files before rows (delete_account.go:68-79). Events, community events and post edits delete replaced files.
- M6, KLIPY typing: search waits 350 ms and does not retry (GifPicker.tsx:53-65).
- M6, email retries: 5 tries at most, none after a permanent refusal (email_service.go:70-86).
- M4, photo sizes: the app shrinks photos before upload, and post lists use the smaller copies (compressImage.ts:14-18; PostMedia.tsx:70-73).

## Not applicable

- M1 and M2, GPU, autoscaling and preview environments: none in the repository.
- M3, metrics labels and trace sampling: no metrics or tracing system.
- M4, cross-region replication and NAT gateways: no infrastructure code. Where the server stands relative to the Jakarta buckets is outside the repository.
- M6, SMS, maps, payment and model calls: none exist.
- M7, CI on push: no pipeline runs on a push.
