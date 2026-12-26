# Structure — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Summary

9 findings after merging doubles: 5 medium, 4 low.

## Findings

### A-01 — Post creation exists twice, and the community copy accepts an empty post

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `A3:backend/webapi/controller/thread/thread_controller.go:A3, A6`
- Anchor: A3, A6
- Evidence:
  - `backend/webapi/controller/thread/thread_controller.go:72-74` refuses an empty post.
  - `backend/webapi/controller/community/community_thread_controller.go:135-147` falls back to the JSON body and then creates, with no such check.
  - `backend/application/usecase/thread/thread_service_command.go:178-208` checks only the maximum length.
  - Upload, poll and rollback code is repeated at `thread_controller.go:86-99` and `community_thread_controller.go:149-162`.
  - The community copy ignores `day` and `reply_permission` without an error.
- Cost: a direct API call puts blank posts in a community. Every new post rule must be added in two controllers and two service methods.
- Fix: one create use case that takes an optional community id, media and poll, and owns the empty check and rollback.
- Guard: a table test that runs the same invalid inputs against both routes.

### A-02 — Length limits are typed by hand in use cases and disagree with the app

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `A3:frontend/components/profile/rules.ts:A3, backend rule 1 (`backend/CLAUDE.md:230`)`
- Anchor: A3, backend rule 1 (`backend/CLAUDE.md:230`)
- Evidence:
  - **Bio:** 160 in `frontend/components/profile/rules.ts:12`; 500 in `backend/application/usecase/user_profile/user_profile_service.go:125` and `backend/application/usecase/auth/auth_service.go:220`.
  - **Name:** maximum 50 in `rules.ts:3`; no maximum in `backend/domain/model/user/user.go:17-27`.
  - **Post, 500:** `backend/application/usecase/thread/thread_service_command.go:24,180,218`.
  - **Message, 5000:** `backend/application/usecase/chat/chat_service.go:66,207` and `backend/application/usecase/share/share_service.go:83`.
  - **Category, 100:** `backend/application/usecase/category/category_service.go:28,43`.
  - **Event comment:** `frontend/components/community-events/Comments.tsx:167` counts `.length`, while the backend counts runes, so emoji-heavy text is refused early.
- Cost: the API accepts names of any length and bios the app then refuses to save again. Changing one limit means finding up to three copies.
- Fix: constants and `Validate…` methods on the domain models, as `backend/domain/model/event/event.go:69-74` does. Agree on bio and name values.
- Guard: a test that compares the domain constants with the frontend rules.
- **Also seen by:** database.

### A-03 — `*gorm.DB` is part of domain repository interfaces

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** drift · **Status:** new
- **Fingerprint:** `A1:backend/domain/repository/community/i_repository.go:A1, backend rule 3`
- Anchor: A1, backend rule 3
- Evidence:
  - `backend/domain/repository/community/i_repository.go:10,11,14`, `backend/domain/repository/community_member/i_repository.go:15`, `backend/domain/repository/community_rule/i_repository.go:12-14`.
  - `backend/application/usecase/community/community_service.go:109-125,195-222` runs the transactions.
- Cost: community create and update cannot use a fake repository. The use case has to know which writes share a transaction.
- Fix: `CreateWithRules` and `UpdateWithRules` on the community repository, like `RegisterAccount` on the user repository.
- Guard: the same import test, with `gorm.io` banned in `domain/repository`.

### A-04 — Session checks and Redis key names are copied across layers

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `A3:backend/application/usecase/auth/auth_service.go:A3`
- Anchor: A3
- Evidence:
  - **`session:%s`:** `backend/application/usecase/auth/auth_service.go:110`, `backend/webapi/middleware/auth_middleware.go:59,97`, `backend/webapi/socket/socket.go:182`.
  - **Three separate checks:** `auth_middleware.go:56-67`, `:94-102` and `socket.go:169-192`, each with its own handling of a Redis miss or outage.
  - **`user:%d:avatar`:** `backend/webapi/utils/feed_builder.go:48` and `backend/application/usecase/user_profile/user_profile_service.go:33`.
  - **`user:meta:%d`:** `feed_builder.go:221` and `backend/infrastructure/repository/user/user_repository.go:253`, held together by a "Kept in sync" comment.
- Cost: renaming one copy silently leaves stale names or photos. A change to session policy can miss the socket.
- Fix: one session checker used by all three callers, and one key-builder package.
- Guard: a test that fails on these key literals outside that package, and one outage test over all three entry points.

### A-05 — WebAPI and Application import concrete Infrastructure

- **Severity:** medium · **Effort:** L · **Confidence:** confirmed · **Kind:** drift · **Status:** new
- **Fingerprint:** `A1:backend/webapi/utils/feed_builder.go:A1, backend rules 2 and 4 (`backend/CLAUDE.md:231,233`)`
- Anchor: A1, backend rules 2 and 4 (`backend/CLAUDE.md:231,233`)
- Evidence:
  - **WebAPI:** `backend/webapi/utils/feed_builder.go:19`, `backend/webapi/middleware/auth_middleware.go:17-18`, `backend/webapi/middleware/rate_limit.go:6`, `backend/webapi/socket/socket.go:17-18`, `backend/webapi/controller/feedback/feedback_controller.go:14`, `backend/webapi/router/router.go:6`.
  - **Application:** `backend/application/usecase/auth/auth_service.go:35-36`, `backend/application/usecase/verification/verification_service.go:23-24`, `backend/application/usecase/email/email_service.go:14-15`.
  - **GORM errors in use cases:** `auth_service.go:349,434`, `backend/application/usecase/community/community_service.go:274`, `backend/application/usecase/user_settings/user_settings_service.go:28,36`.
- Cost: auth logic cannot be tested without live Postgres and Redis (`backend/application/usecase/auth/change_password_test.go:11-13`). The session rules are the least cheaply tested code.
- Fix: small domain interfaces for sessions, rate limit and mail; repositories translate `gorm.ErrRecordNotFound`. Start with auth.
- Guard: an import-direction test over `go list`, with a shrinking allow-list.
- **Also seen by:** records and drift, tests and guards.

### A-06 — About 20 DTOs, methods and helpers are never used

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `A7:backend/domain/model/thread_media/thread_media.go:A7`
- Anchor: A7
- Evidence:
  - **Whole DTO files** (under `backend/webapi/dto/`): `like`, `repost`, `bookmark`, `upload`, `user_profile_media`.
  - **Single DTO types** (same folder): `auth_dto.go:51`, `chat_dto.go:119,128`, `community_rule_dto.go:5`, `event_dto.go:92`, `faculty_dto.go:15`, `thread_dto.go:26,35,56,63`, `thread_media_dto.go:3`, `thread_poll_dto.go:32`, `user_profile_dto.go:65`.
  - **Domain type:** `backend/domain/model/thread_media/thread_media.go:68`.
  - **Repository code:** `thread_poll_repository.go:335-343` ("unused helper kept for future debug"), `backend/infrastructure/repository/faculty_location/faculty_location_repository.go:59,84`, `backend/infrastructure/repository/chat_media/chat_media_repository.go:23`.
  - **Service methods:** `thread_media_service.go:210,218-248`, `thread_poll_service.go:106`, `backend/application/usecase/user/user_service.go:39-53`, `backend/application/usecase/follow/follow_service.go:138`, `backend/application/usecase/notification_user_mute/notification_user_mute_service.go:40`, `backend/application/usecase/user_block/user_block_service.go:48`.
  - **Dead branch:** `EventIDUpdated` is declared at `backend/domain/model/thread/thread.go:69`, read at `backend/infrastructure/repository/thread/thread_repository_write.go:63,75`, and set nowhere.
  - **Frontend:** `LoaderCircle` and `Film` in `frontend/components/ui/icons.tsx:48,81`; `ThreadResponse` in `frontend/lib/services/threads.ts:51`.
- Cost: `thread_media_service.Delete` looks like the way to delete media and is not. Dead response types suggest contracts the API does not have.
- Fix: delete them in one commit.
- Guard: a Go dead-code check, plus an unused-export check for the frontend.

### A-07 — Two cache abstractions exist, and most of the domain one is unused

- **Severity:** low · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `A4:backend/domain/repository/cache/i_repository.go:A4, A7`
- Anchor: A4, A7
- Evidence:
  - `backend/domain/repository/cache/i_repository.go:8-43` declares 17 methods. Only `ClearAll`, `MGet`, `MSet` and `Delete` are called through it.
  - `backend/webapi/utils/feed_builder.go:28-30,37,77-83` holds the concrete cache and also gets the interface by type assertion on the profile service (`user_profile_service.go:78-80`).
  - Uncalled in `backend/infrastructure/cache/cache.go`: `SIsMember` 317, `GetCounter` 355, `ZAddReplace` 377, `ZRevRangeWithScores` 398.
- Cost: if the profile service is wrapped or faked, avatar caching turns off with no error. Readers must learn two APIs.
- Fix: cut the interface to the four used methods, inject it explicitly, and delete the dead methods.
- Guard: a Go dead-code check in CI.

### A-08 — The storage interface exists, but 12 use cases and one controller take the concrete struct

- **Severity:** low · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `A5:backend/domain/service/storage/i_service.go:A5, A3`
- Anchor: A5, A3
- Evidence:
  - Interface: `backend/domain/service/storage/i_service.go:9-14`. Concrete use in a controller: `backend/webapi/controller/share/share_controller.go:8,17`.
  - The use cases are auth, chat_media, chat_room, community, community_event, event, feedback_media, notification, share, thread_media, thread_poll and user_profile.
  - Upload steps are rewritten at `backend/application/usecase/event/event_service.go:269-293`, `backend/application/usecase/thread_media/thread_media_service.go:139-196` and `backend/application/usecase/thread_poll/thread_poll_service.go:197-238`.
- Cost: the first two findings cannot be tested with a fake storage until this changes.
- Fix: take the interface in constructors and share one upload helper.
- Guard: the fake-storage tests from the first two findings.

### A-09 — Backend routes have no client

- **Severity:** low · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `A7:backend/webapi/router/community/community_routes.go:A7`
- Anchor: A7
- Evidence:
  - `backend/webapi/router/trending_thread/*.go:12` GET `/trending-threads`, with 529 lines in 8 files behind it
  - `backend/webapi/router/email/*.go:11` POST `/email/send`
  - `backend/webapi/router/community/community_routes.go:24` GET rules
  - `backend/webapi/router/community_event/*.go:18` invitee candidates, and `:32` DELETE reaction
  - `backend/webapi/router/admin/*.go:26` GET `/roles/:id`
  - `backend/webapi/router/violation/*.go:12`
  - `backend/webapi/router/faculty/*.go:15-16`
  - `backend/webapi/router/user/*.go:30-32` own following, followers and requests
- Cost: each is maintained, authorised and kept compiling for nobody. `/email/send` also keeps an admin-only mail sender exposed.
- Fix: delete the routes, then the code only they reach. Confirm `/trending-threads` is not planned with the hidden Leaderboard.
- Guard: a script that compares registered routes with `frontend/lib/services`.

## Noted, lower value

- A2/A12: `router.Register` takes 50 positional parameters (`backend/cmd/bootstrap/server.go:105-156`). `router.go` changed 64 times and `cmd/main.go` 107 times. Pass the `Controllers` struct.
- A9: errors are matched by English text on both sides: `backend/webapi/controller/_shared/ctrl_helpers.go:85-101` and `frontend/lib/errorText.ts:5-62`. Rewording a message changes the status or the shown text.
- A3: some controllers map errors by hand and skip `HandleServiceError`: `thread_controller.go:257-262,297-305`, `community_pin_controller.go:51`, `community_thread_pin_controller.go:61-63`, `event_thread_pin_controller.go:53-55`, `user_settings_controller.go:28,55`.
- A6: `UpdateProfile` saves in steps, so a campus cooldown error can follow a saved name (`user_profile_service.go:139-278`). Faculty is set separately at `user_profile_controller.go:208-212`.
- A6: `community_event_service.go:188-197` saves the event, then the invitees. If the second step fails, the caller gets an error but the event exists.
- A6: chat live events are sent from controllers (`chat_controller.go:97`) and from a use case (`share_service.go:123`).
- A14: controllers import each other's helpers (`community_thread_controller.go:119,125,130,144`). See Layout.
- A3: `event_controller.go:163-173` has its own admin check beside `middleware.AdminOnly`.
- A7: the JWT issuer check (`auth_middleware.go:146-148`) cannot fire, because tokens never set `iss` (`auth_service.go:476-485`).
- A11: `JWT_SECRET` is read in three places. `auth_service.go:502` reads it per token and calls `log.Fatal` at request time.
- Frontend rule: `frontend/components/**/GifPicker.tsx:7-8,34-42,58-65` fetches inside the component.
- A14: `frontend/hooks/useCreatePost.ts:4` and `frontend/stores/composeStore.ts:2` import a type from a component folder.
- A2: files holding several jobs: `auth_service.go` (507 lines: accounts, sessions, tokens, OTP) and `feed_builder.go` (481 lines: caching and mapping).
- A15: `utils` names two Go packages. `frontend/components/ui/avatar.tsx` sits beside `shared/Avatar.tsx`.
- `thread_repository_write.go:137-138` describes `Delete` but sits above `LeaveCommunity`.

## Probed and clean

- Rule 6: no files in backend layer roots.
- Dependency direction: no non-test Infrastructure code imports Application or WebAPI.
- Tags: inline `tag:` strings occur only in `tag_keys.go`.
- A17: strict TypeScript, no `any`, no `@ts-ignore`.
- Frontend rules: no default exports outside `app/`, no component `dynamic()` without `ssr:false`, no shared code importing `app/`.
- Dead code: every frontend component, hook and lib file has an importer. No unused CSS class was found; the admin colour classes are built dynamically.

## Not applicable

- A16: two parts in different languages, with no shared package.
