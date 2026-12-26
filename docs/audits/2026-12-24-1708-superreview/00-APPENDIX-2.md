# Appendix — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Drift seen

**Performance**

- `backend/CLAUDE.md:83` says the tag set TTL is 24h; `backend/infrastructure/cache/cache.go:495` sets 48 hours.
- `backend/application/usecase/follow/follow_service.go:170-171` says a page holds at most 20 people; `backend/application/helper/pagination.go:7` allows 100.
- `backend/infrastructure/repository/thread/for_you.go:63-64` says every source is small; `backend/infrastructure/repository/thread/for_you.go:82-84` has no limit on followed people.
- `backend/infrastructure/repository/thread/thread_repository_write.go:137-139`: the comment for `Delete` sits above `LeaveCommunity`.

**Scalability**

- backend/CLAUDE.md, "Cache invalidation tiers", says the tag time limit is 24h; backend/infrastructure/cache/cache.go:495 sets 48 hours.
- frontend/lib/liveSocket.ts:55 says a restart does not bring everyone back at once; lines 9 and 56-62 bring them back within 250 to 500 ms.
- backend/application/usecase/notification/notification_service.go:29-30 says many likes at once do not send the same row again and again; frontend/hooks/useActivity.ts:109-110 asks for the count after each one.

**Structure**

- `backend/CLAUDE.md:231` says WebAPI never imports Infrastructure; `backend/webapi/utils/feed_builder.go:19` does.
- `backend/CLAUDE.md:233` says Application never knows concrete Infrastructure; `backend/application/usecase/auth/auth_service.go:35-36` does.
- `backend/CLAUDE.md` rule 3 (line 232) says Domain imports the standard library only; `backend/domain/repository/community/i_repository.go:10` uses `*gorm.DB`. Line 13 of the same file also allows GORM tags.
- `backend/CLAUDE.md:216-222` lists the upload types without `community_event_banner`; `backend/application/usecase/storage/storage_service.go:38` has it.
- `backend/domain/model/user/user.go:17` says the name rule mirrors the frontend; `frontend/components/profile/rules.ts:3` also has a maximum of 50.
- `docs/api-coverage-report.md:2` is dated 2026-05-23 and lists the report routes as not called (`:26-30`); the app now has a report window (`frontend/components/post/ReportWindow.tsx`).

**Database**

- `backend/CLAUDE.md` "Counters" requires one transaction; `backend/infrastructure/repository/chat_room/chat_room_repository.go:318-333` does not use one.
- The event review model says `AdminID` is `not null`; `backend/infrastructure/migration/sql/0024_delete_account.sql:6` made it nullable.
- `backend/infrastructure/migration/sql/0021_own_feeds.sql:1` says a feed has topics "or" people; `backend/infrastructure/repository/thread/thread_list.go:224-230` combines both.
- The comment about `Delete` sits on `LeaveCommunity` (`backend/infrastructure/repository/thread/thread_repository_write.go:137-139`).
- The comments on `ValidateName` and `ValidateUsername` say they mirror the frontend, but the name maximum is missing (`backend/domain/model/user/user.go:17`).

**Caching**

- `backend/CLAUDE.md:83` says the tag TTL is 24 h; `backend/infrastructure/cache/cache.go:495` has 48 h, and `backend/infrastructure/repository/faculty/faculty_repository.go:69` still says they are equal.
- `backend/CLAUDE.md:89` says avatars come from `user:meta:&lt;uid&gt;`; `backend/webapi/utils/feed_builder.go:47-49` and `:212-216` read them from `user:&lt;uid&gt;:avatar`, and `user:meta` holds only the faculty.
- `backend/CLAUDE.md:94` says a faculty change drops `user:id` and `profile:user`; `backend/infrastructure/repository/user_faculty/user_faculty_repository.go:111-123` drops only `userfaculty:user` and `user:meta`. No reader found stale.
- `backend/CLAUDE.md:174` says only admin changes and deleted accounts clear everyone's search pages; `backend/infrastructure/repository/community/community_repository.go:100` does it on every community edit.

**Infrastructure**

- docs/GOING_LIVE.md:25 says only the three `NEXT_PUBLIC_*` addresses are fixed at the build; frontend/next.config.ts:19-25 fixes `API_URL` there too.
- CLAUDE.md:34 says `go run ./cmd/main.go` uses `backend/.env`; no Go code loads that file and `go.mod` has no dotenv library, so the variables must be exported first.
- CLAUDE.md:37-40 calls `docker compose up --build` the full stack; docker-compose.yml:67-79 has the frontend commented out.
- backend/cmd/bootstrap/server.go:74 says the app works without Redis; auth_service.go:385-387 refuses every login then.

**Frontend**

- `DESIGN.md:51` puts Saved, Liked and Archive in the left menu, and `:49` says the menu shows icons under 1000 px. These three have no icon there.
- DESIGN.md says a failed post stays in the feed with its text. The composer keeps it in the window instead (`frontend/components/compose/Composer.tsx:232-236`).
- `frontend/components/layout/Page.tsx:17` describes Back differently from what `:49-52` does when the earlier page was another site.

**Reliability**

- backend/CLAUDE.md:182 says "On a stop signal the server closes live connections, finishes requests and the emails being sent"; backend/cmd/bootstrap/server.go:168 starts a shutdown that cancels the context of those requests, and backend/cmd/main.go:29-32 skips the emails after a timeout.
- backend/CLAUDE.md:73 says "The app must keep working when Redis is down"; backend/infrastructure/repository/chat_room/chat_room_repository.go:349 and :376 return an error for a saved change when only Redis failed.
- backend/infrastructure/repository/thread/thread_repository_write.go:137-138 has the comment for `Delete` above `LeaveCommunity`; `Delete` starts at line 157.

**Events**

- backend/CLAUDE.md, "Running it", says the server finishes the emails being sent on a stop signal; backend/cmd/main.go:29-32 skips that when shutdown times out.
- backend/CLAUDE.md, "Live events", says signing out closes the connection; backend/application/usecase/auth/auth_service.go:324-327 closes nothing when Redis fails.

**Access**

- `frontend/app/about/(text)/privacy/page.tsx:88` says only approved people see the full profile of a private account; `backend/webapi/controller/user_profile/user_profile_controller.go:318-344` returns bio, banner, faculty and campus to anyone.
- `backend/infrastructure/repository/thread/thread_repository_query.go:76` says only the post itself is checked; `backend/infrastructure/repository/thread/thread_list.go:343-370` also returns its parent.

**Operability**

- `backend/CLAUDE.md:182` says "without Redis the app still works"; `backend/application/usecase/auth/auth_service.go:385-387` and `:426-431` refuse sign-in and renewal, and `backend/application/usecase/email/email_service.go:48-50` cannot queue codes. People already signed in keep working until their token ends, one hour by default.
- `backend/CLAUDE.md:165` says controllers answer every service error with `HandleServiceError`; about a dozen answer 500 directly, for example `backend/webapi/controller/category/category_controller.go:37`.
- `backend/infrastructure/repository/thread/thread_repository_write.go:137-139`: the comment that describes `Delete` sits above `LeaveCommunity`.

**Tests and guards**

- `CLAUDE.md:67` says the tests clear both servers. `testdb.go:35-58` uses its own Postgres schema and empties only Redis.
- `CLAUDE.md:69` shows a `postgres://` address. `testdb.go:39` appends ` search_path=`, which that form cannot take.
- The storage table in `backend/CLAUDE.md` leaves out `community_event_banner`.

**Records and drift**

- All drift is filed above; this is the Records domain.

**Dependencies**

- `frontend/README.md:21` says the project loads the Geist font; `frontend/app/layout.tsx:2` loads DM Sans.

**Client delivery**

- `frontend/CLAUDE.md:60` says `PostList` unloads posts that are far away; `frontend/components/feed/PostList.tsx:135-141` keeps every post mounted and only skips drawing.

**System design**

- `backend/CLAUDE.md`, "Cache invalidation tiers", says the tag TTL is 24h; `backend/infrastructure/cache/cache.go:495` has 48h.
- `backend/CLAUDE.md`, "Redis cache", says the app must keep working without Redis; `backend/application/usecase/auth/auth_service.go:385-387` refuses every new sign-in then.
- `backend/CLAUDE.md`, rule 4, says application code knows only domain interfaces; three use cases import infrastructure (listed under Noted).

**Cost**

- backend/CLAUDE.md:213-224 lists the upload types without `community_event_banner`; backend/application/usecase/storage/storage_service.go:38 has it.
- backend/infrastructure/repository/thread/thread_repository_write.go:137-138 describes `Delete`, but stands above `LeaveCommunity`.

## Gates

| Gate | Result |
|---|---|
| `go vet ./...` | pass |
| `go test` with a database | 78 pass, 1 flaky (`TestUploads`, chunked case), 0 skipped |
| `npx tsc --noEmit` | pass |
| `npm run lint` | pass |
| `npm run build` | pass |

## Domains not run

| Domain | Reason |
|---|---|
| 17 AI and model integration | the app has no AI |
