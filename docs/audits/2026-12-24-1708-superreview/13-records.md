# Records and drift — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Summary

8 findings after merging doubles: 6 medium, 2 low.

## Findings

### K-01 — The Privacy list of what is kept leaves out data the app stores

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** drift · **Status:** new
- **Fingerprint:** `K2:frontend/app/about/(text)/privacy/page.tsx:Privacy page, "What we keep"`
- Anchor: Privacy page, "What we keep"
- Evidence:
  - The list: `frontend/app/about/(text)/privacy/page.tsx:26-54`
  - Time you read each chat: `backend/infrastructure/migration/sql/0013_chat_read_time.sql:2`, described at `backend/CLAUDE.md:144`
  - Muted people: `backend/infrastructure/migration/sql/0001_tables.sql:424-426`
  - Dated old and new names, usernames and campus: `backend/infrastructure/migration/sql/0001_tables.sql:443-445`; campus write at `backend/application/usecase/user_profile/user_profile_service.go:227-228`
- Cost: the page is the legal notice under Law 27/2022, and other people see the read time.
- Fix: add read times, mutes and the change history, each with how long it is kept.
- Guard: test that every table with a link to `users` is on a reviewed list naming its Privacy line.

### K-02 — The go-live check "the log shows the real address of a visitor" cannot be done

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** drift · **Status:** new
- **Fingerprint:** `K8:docs/going_live.md:docs/GOING_LIVE.md`
- Anchor: `docs/GOING_LIVE.md` section 4
- Evidence:
  - Instruction: `docs/GOING_LIVE.md:57`; consequence of a wrong setting: `:17`
  - Addresses are logged only for event deletion, admin decisions and revoked sessions: `backend/webapi/controller/event/event_controller.go:136`, `:224`; `backend/webapi/controller/report/report_controller.go:113`; `backend/webapi/middleware/auth_middleware.go:99`
  - The once-a-minute line has no address: `backend/webapi/middleware/numbers.go:88-89`
- Cost: the operator sees no address and may launch with `TRUSTED_PROXIES` wrong. Then all students share one address limit.
- Fix: tell the operator to log in and read the IP in the new-login email, which uses the same `ClientIP`.
- Guard: none needed beyond the corrected step.

### K-03 — `docs/api-coverage-report.md` is a stale worklist with "High" items

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** drift · **Status:** new
- **Fingerprint:** `K3:docs/api-coverage-report.md:docs/api-coverage-report.md`
- Anchor: `docs/api-coverage-report.md`
- Evidence:
  - Dated 2026-05-23, lists open gaps by priority: `docs/api-coverage-report.md:2`, `:119-130`
  - Says reporting is "completely absent" (`:125`); the frontend renders `ReportWindow` in `frontend/components/profile/ProfileView.tsx`
  - Lists an AI summary route as ready (`:38`, `:127`); the thread router has none
  - Lists `/events/me`, `/events/joined/me` and event pin routes (`:46-49`, `:58-59`); the event router no longer has them
- Cost: it reads as a live backlog and sends work to finished or removed features.
- Fix: delete it. `frontend/CLAUDE.md:73` already says route lists go out of date.
- Guard: none.

### K-04 — Two About-page specs contradict DESIGN.md and the built page

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** drift · **Status:** new
- **Fingerprint:** `K5:docs/about_technical_implementation.md:docs/about_technical_implementation.md`
- Anchor: `docs/about_technical_implementation.md`, `docs/COMPANY_PROFILE_NOTE.md`
- Evidence:
  - "This document is the build spec": `docs/about_technical_implementation.md:6`; "Source of truth": `docs/COMPANY_PROFILE_NOTE.md:3`
  - They order nine components such as `AboutNav` and `AboutHero` (`docs/about_technical_implementation.md:49-61`); `frontend/components/about/` holds only `AboutHeader.tsx`, `Samples.tsx` and `TextNav.tsx`
  - They require fixed light colours, monospace capitals and Lucide icons (`docs/COMPANY_PROFILE_NOTE.md:52-81`); `DESIGN.md:21`, `:39`, `:42` set shared variables, DM Sans and both themes
  - The profile copy advertises the leaderboard (`docs/COMPANY_PROFILE_NOTE.md:127`), which is hidden: `frontend/next.config.ts:13-14`
- Cost: an agent asked to change `/about` can rebuild the rejected design.
- Fix: delete both, or mark them as history at the top.
- Guard: none.

### K-05 — Closing an account for breaking the rules does not keep the person out

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** drift · **Status:** new
- **Fingerprint:** `K2:frontend/app/about/(text)/terms/page.tsx:docs/GOING_LIVE.md`
- Anchor: `docs/GOING_LIVE.md` section 5, "You close the account"
- Evidence:
  - Terms promise closure for serious cases and an appeal by email: `frontend/app/about/(text)/terms/page.tsx:89-90`
  - The operator step is one SQL update, and the job deletes within an hour: `docs/GOING_LIVE.md:71`
  - The person is then told "You can create a new account with this email address": `backend/application/usecase/email/email_service.go:169-175`
  - Registration checks only whether the email exists: `backend/application/usecase/auth/auth_service.go`, `ExistsByEmail` check
  - The SQL skips session sign-out and event-cancelled notices, which `RequestDeletion` does: `backend/application/usecase/auth/delete_account.go:34-41`
- Cost: a removed harasser can rejoin the same hour. A mistaken closure cannot be reversed, so the appeal is empty. An open access token can keep working until the job runs.
- Fix: add a suspended state that blocks login and re-registration, ends sessions, and deletes after an appeal period. Until then, correct the runbook.
- Guard: test that a closed email cannot log in, refresh or register.

### K-06 — `docs/DATABASE_SCHEMA.md` describes a database that no longer exists

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** drift · **Status:** new
- **Fingerprint:** `K2:docs/database_schema.md:docs/DATABASE_SCHEMA.md`
- Anchor: `docs/DATABASE_SCHEMA.md`
- Evidence:
  - Lists `reposts`, `event_pins`, `chat_reads`, `feedback_votes`: `docs/DATABASE_SCHEMA.md:17-27`, `:330`, `:520`, `:686`
  - Dropped: `backend/infrastructure/migration/sql/0004_chat_read_position.sql:9`, `0015_events.sql:15`, `0016_feedback.sql:2`. No migration creates `reposts`
  - Names GORM models as its source (`:3`); `backend/CLAUDE.md:61` says SQL is the truth
  - No mention of `notifications`, `post_seen`, `post_hidden`, `post_views`, `follow_requests`, `community_bans`, `feed_people` or `job_runs`
  - It was still edited on 24 December 2026 (commits `1669b12`, `4f80696`), so it looks current
- Cost: an agent or developer writes queries against missing tables and misses the privacy-sensitive ones.
- Fix: delete it. The migrations and the admin Database page already describe every table.
- Guard: none if deleted; otherwise a test comparing its table names with the migrated schema.

### K-07 — The News page says shipped features are still to come

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** drift · **Status:** new
- **Fingerprint:** `K2:frontend/app/about/(text)/news/sunibgram-enters-beta/page.tsx:BetaNewsPage`
- Anchor: `BetaNewsPage`
- Evidence:
  - "What comes later" lists messages, events, search, mentions and private accounts: `frontend/app/about/(text)/news/sunibgram-enters-beta/page.tsx:28-35`
  - The About page offers messages and events now: `frontend/app/about/page.tsx:46-57`
  - It says "Today we open", dated 2026-06-03 (`frontend/lib/news.ts:11-15`); the profile says pre-launch with no users
- Cost: a first visitor reads that half the app is missing, under a date before the launch.
- Fix: rewrite and redate it on launch day, or remove the item until then.
- Guard: a line in `docs/GOING_LIVE.md` section 4.

### K-08 — `NEXT_PUBLIC_APP_URL` is documented as a build setting, but the Docker build ignores it

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** drift · **Status:** new
- **Fingerprint:** `K8:docs/going_live.md:frontend/Dockerfile`
- Anchor: `frontend/Dockerfile` build arguments
- Evidence:
  - Documented: `docs/GOING_LIVE.md:25`, `frontend/CLAUDE.md:83`, `:87`
  - `frontend/Dockerfile` declares arguments for the API, socket and KLIPY values only
  - Fallback is the page's own address: `frontend/lib/shareUrl.ts:2-5`, `:10-13`
- Cost: small. Shared links are wrong only when the site is opened at an address other than the public one.
- Fix: add the `ARG` and `ENV` lines, or drop the setting.
- Guard: none.

## Noted, lower value

- [K8] `frontend/README.md:1-36` is the create-next-app text. It names Geist (`:21`) and Vercel (`:32-36`); the app uses DM Sans (`frontend/app/layout.tsx:2`) and Docker.
- [K2] `docs/GOING_LIVE.md:69` corrects a birthday or faculty by raw SQL without clearing the cache. Profiles are cached 5 minutes and faculties 24 hours (`backend/infrastructure/cache/cache.go:17-18`), so a corrected faculty shows late.
- [K2] `frontend/CLAUDE.md:63` says every JPEG is redrawn, which removes its location. On failure the original is uploaded: `frontend/components/compose/parts.ts:69`, `frontend/components/compose/PollFields.tsx:33`.
- [K5] `frontend/CLAUDE.md:26` forbids `fetch()` in a component; `frontend/components/chat/GifPicker.tsx:37` does it. Frontend owns this.
- [K9] No record explains how to find or clean stored files that no row names.

## Probed and clean

- K2, retention: seen posts are deleted 30 days after last seen (`backend/infrastructure/scheduler/jobs.go:37-48`). Codes last 10 minutes and are purged a week after expiry (`verification_service.go:132`, `:178-184`).
- K2, account deletion: 30-day wait, login keeps the account, completion email, reports lose the account link (`delete_account.go:17-64`, `0001_tables.sql:465`). Replies by others stay, because the parent columns have no foreign key.
- K2, birthday and gender: returned only on self-view (`user_profile_controller.go:273-276`).
- K2, message text is encrypted before saving (`chat_service.go:89-93`). GIF addresses are limited to KLIPY (`backend/domain/model/chat/chat.go:14-23`).
- K2, other companies: the emoji picker uses native emoji, so its CDN is not called (`EmojiPanel.tsx:41`). A search for external addresses in frontend code found only KLIPY.
- K2, algorithm page: order, 12-hour half-life, three-person gap, new-voice place and three-view limit match `for_you_rank.go:16-43`.
- K2, Help: three codes per 10 minutes (`verification_service.go:88`).
- K2, server log: fixed size (`docker-compose.yml:61-65`).
- K2, `DESIGN.md` colour table matches `frontend/app/globals.css:5-16`, `:30-41`. The four-screen preload matches `PostList.tsx:75`.
- K8, settings: every backend variable read by `os.Getenv` is in `CLAUDE.md:79-91`, apart from the test ones named at `:69`. The `COS_*` names were not matched by that search.
- K8, every file named in the `frontend/CLAUDE.md` reuse table exists.

## Not applicable

- K4: no decision records exist; module merges are listed in `backend/CLAUDE.md` and are deliberate.
- K6: the records define no schema, page cap, index or log.
- K7: I found no script or check in the repository that parses the records. I did not open `.claude/settings.json`.
