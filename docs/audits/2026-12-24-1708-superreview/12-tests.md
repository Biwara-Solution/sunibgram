# Tests and guards — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Summary

9 findings after merging doubles: 6 high, 3 medium.

## Findings

### G-01 — The rule for who may reply exists twice, and only the display copy is tested

- **Severity:** high · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `G3:backend/infrastructure/repository/thread/thread_list_test.go:ThreadService.enforceReplyPermission`
- **Anchor:** `ThreadService.enforceReplyPermission`
- **Evidence:**
  - `backend/infrastructure/repository/thread/thread_list_test.go:196-214` tests the SQL flag `CannotReply`.
  - The Go copy that refuses the reply is `backend/application/usecase/thread/thread_service_command.go:379-419`. No test reaches it.
  - The other reply checks are also untested, `:65-119`: block, private account, private community, ban.
  - So are the private-account refusal in `Repost` (`:328-339`) and the admin check in `RemoveFromCommunity` (`:309-311`).
- **Cost:** The app can hide the reply box while the server accepts the reply, or the reverse.
- **Fix:** Run the cases of `thread_list_test.go` through `Create` as well.
- **Guard:** One table that asserts `CannotReply` equals "`Create` was refused" for each permission.

### G-02 — No automation runs any check, and the main documented test command passes while skipping the database tests

- **Severity:** high · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `G8:claude.md:.github/workflows`
- **Anchor:** `.github/workflows`
- **Evidence:**
  - `CLAUDE.md:21` asks a person to run the checks before a commit.
  - The only workflow, `.github/workflows/deploy.yml:3-5`, starts by hand and has no vet, test, type check or lint step. There are no Git hooks and no Makefile.
  - `CLAUDE.md:62` gives plain `go test ./...`. `testdb.go:24-26` then skips every test that opens the database, in 31 test files. `backend/webapi/middleware/auth_middleware_test.go:53-55` skips too.
- **Cost:** The privacy, deletion and count tests can be broken for weeks behind a green result.
- **Fix:** One workflow on push with Postgres and Redis services: `go vet`, `go test -p 1`, `tsc --noEmit`, `eslint`, `next build`. The manual deploy can stay as it is.
- **Guard:** In that workflow, set a variable that turns the skip in `testdb.go` into a failure.

### G-03 — Chat and group rules in the use cases have no test

- **Severity:** high · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `G4:backend/application/usecase/chat_room/chat_room_service.go:ChatService`
- **Anchor:** `ChatService`, `ChatRoomService`
- **Evidence:**
  - `chat_service.go:50-101`: member, block, and reply in the same room.
  - `chat_service.go:165-185`: hides shared posts the reader may not open.
  - `chat_service.go:187-196`: unsend your own message only.
  - `backend/application/usecase/chat_room/chat_room_service.go:41-47`: block on a private room.
  - `chat_room_service.go:100-124`: 100 people, and blocks.
  - `chat_room_service.go:240-295`: owner only.
  - `chat_room_repository_test.go` covers repository facts only. No test builds either service.
- **Cost:** Losing one of these checks leaks private posts, or lets a blocked person write, with tests green.
- **Fix:** One `testdb` test per service, with a table of person, action and expected error.
- **Guard:** Those tests.

### G-04 — Sign-up, code sending, refresh and logout have no test of the working path

- **Severity:** high · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `G10:backend/application/usecase/auth/auth_service.go:AuthService.Register`
- **Anchor:** `AuthService.Register`, `VerificationService.SendCode`
- **Evidence:**
  - `backend/application/usecase/auth/auth_service.go:137-240` (Register), `:443-455` (refresh success) and `:458-469` (Logout) are not called for success by any test. `outage_test.go` covers only the refused and transient refresh.
  - The login limit at `auth_service.go:345-358` is untested. So is the sign-out after a reset at `:318`.
  - `backend/application/usecase/auth/forgot_password_test.go:19,26` stores a bcrypt code. Real codes are `v2:` HMAC, written at `backend/application/usecase/verification/verification_service.go:48-52,128-133` and checked at `:58-66`. That branch never runs in a test.
- **Cost:** A break in the real code format stops every sign-up and password reset, with tests green.
- **Fix:** One flow test with a fake mailer that captures the code: `SendCode`, `VerifyCode`, `Register`, `RefreshToken`, `Logout`, then a refused refresh. Make the reset test use `SendCode` too.
- **Guard:** That flow test.

### G-05 — Admin checks and event states in the community and event services have no test

- **Severity:** high · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `G4:backend/application/usecase/community/community_member_service.go:CommunityMemberService`
- **Anchor:** `CommunityMemberService`, `CommunityRequestService`, `EventService`
- **Evidence:**
  - `backend/application/usecase/community/community_member_service.go:36-38` (private join), `:60-62` (private list), `:87-93` (nobody promotes themselves), `:100-146` (bans and management).
  - `backend/application/usecase/community_request/community_request_service.go:91-133`: only an admin approves, and only a pending request.
  - `backend/application/usecase/event/event_service.go:130-186`: official events wait for approval, an edit goes back to pending, only the owner or an admin deletes. Review transitions are at `:224-258`.
  - `backend/application/usecase/event_participant/event_participant_service.go:27-32`: refuses events that are not open or are over.
  - Existing tests cover `CanManage` in the domain, plus the repositories. None builds these services.
- **Cost:** A dropped `requireAdmin` line gives any member admin powers unnoticed.
- **Fix:** Role tables per service: stranger, member, newer admin, older admin, banned.
- **Guard:** Those tables.

### G-06 — The frontend has no tests, including the code that keeps people signed in

- **Severity:** high · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `G4:frontend/package.json:frontend/lib`
- **Anchor:** `frontend/lib`
- **Evidence:**
  - `frontend/package.json:5-11` has no test script. A search found no test or spec file.
  - Untested logic: token renewal and retry in `frontend/lib/api.ts:37-53`; undo of a failed like or delete in `frontend/lib/threadCache.ts:50-64`; reconnect and renewal in `frontend/lib/liveSocket.ts:52-63`.
- **Cost:** A mistake in renewal signs everyone out, or repeats requests, and only users would notice.
- **Fix:** Add one test runner and unit tests for these three files. Then one browser flow: sign in, post, reply.
- **Guard:** Run them in the workflow above.

### G-07 — Database tests empty any Redis they are pointed at, and only a comment prevents a wrong target

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `G7:backend/infrastructure/testdb/testdb.go:testdb.Open`
- **Anchor:** `testdb.Open`
- **Evidence:**
  - `backend/infrastructure/testdb/testdb.go:54-58` calls `FlushDB` with no check. The warning is a comment at `:19-20`.
  - `CLAUDE.md:69` shows `TEST_REDIS_ADDR=127.0.0.1:...`, the host of the local development Redis.
  - Running with `-p 1` is also only a comment. Parallel packages would empty each other's data.
- **Cost:** One wrong port signs out every development session and drops queued emails. Without `-p 1`, tests fail at random. Postgres is safe: each test has its own schema (`:35-51`).
- **Fix:** Refuse a Redis that holds keys unless a marker key written by `testdb` is present. Take a Redis lock for the length of a test.
- **Guard:** The refusal itself.

### G-08 — The test for deleted accounts uses hand-written lists, so a new file or count column goes unnoticed

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `G2:backend/infrastructure/repository/user/account_deletion_test.go:account_deletion_test.go`
- **Anchor:** `account_deletion_test.go`
- **Evidence:**
  - The expected files are a fixed list at `backend/infrastructure/repository/user/account_deletion_test.go:344`, and the counts are at `:354-384`.
  - `StoredFiles` also reads community event banners and feedback files (`backend/infrastructure/repository/user/account_deletion.go:101,104`). The fixture has neither, so deleting those two lines would pass.
  - I compared the file columns in the models with `StoredFiles`, and all are covered today. No violation exists now.
- **Cost:** A future file column would leave a deleted person's files in storage, against the Privacy page.
- **Fix:** Add both cases to the fixture. Read all `%object_name` and `%_count` columns from the catalogue and require each to be named in the test.
- **Guard:** The same pattern as `TestEveryTableSaysWhatItHolds` (`backend/infrastructure/migration/migrate_test.go:27-35`).

### G-09 — One backend test fails now and then

- **Severity:** medium · **Effort:** S · **Confidence:** plausible · **Kind:** defect · **Status:** new
- **Fingerprint:** `G9:backend/webapi/middleware/uploads_test.go:TestUploads`
- **Anchor:** `TestUploads`
- **Evidence:**
  - The profile records 78 passing and 1 flaky. The case is `backend/webapi/middleware/uploads_test.go:88`, a chunked body that expects 411.
  - The 411 and 413 answers return at `backend/webapi/middleware/uploads.go:27-34`, before the code at `:41-45` that reads the rest of the body.
- **Cost:** People learn to run the tests again instead of reading a failure. If the cause is real, a browser sees a broken connection instead of "file is too big".
- **Fix:** If confirmed, read a limited part of the body before closing. Otherwise give that case its own connection.
- **Guard:** The same test, run 100 times.
- **Settle:** Run `go test -run TestUploads -count=200 ./webapi/middleware` and read the failing line.

## Noted, lower value

- **G4, blocks:** `user_block_service.go:39-40` ignores every error of the two unfollows, not only "not following". No test checks that a block ends both follows.
- **G4, polls:** own poll, ended poll and wrong option (`thread_poll_service.go:148-164`) are untested. So are the counts when a vote changes (`CastVote`).
- **G4, admin routes:** I read every route file, and all admin routes carry `AdminOnly()` or a check in the controller (`event_controller.go:168`). No test holds this. A table over the registered routes would.
- **G4, roles:** protection of the `user` and `admin` roles (`role_service.go:47-75`) is untested.
- **G4, community events:** who may see or comment (`community_event_service.go:56-96,318-465`) is untested. `UpdateComment` (354-374) lets someone taken off the invite list edit an old comment.
- **G4, smaller gaps:** `share_service.go:66-135` (block skip), `follow_service.go:42-50,172-189`, `bookmark_collection_service.go:82-91`, and the owner checks of the pin services.
- **G11:** nothing limits queries on the feed path, although `DESIGN.md:108` sets 95 of 100 feed requests under 200 ms. The only benchmark, `small_copies_test.go:146`, has no limit. Add a query-count test for `List` and For You with 10 and 40 posts.
- **G3:** three pairs have no comparison test. They are photo names (`small_copies.go:20-31` and `frontend/lib/photo.ts:4-7`), server errors and `frontend/lib/errorText.ts:5-62`, and notice types and `ActivityRow.tsx:29-48`. The notice types match today.
- **G7:** `hub_test.go:28` waits 300 ms and `scheduler_test.go:37` waits 100 ms of real time.
- **G6:** `leaderboard_test.go:40-42` checks only that `GetTopWeekly` returns no error.
- **G2:** `like/counts_test.go` covers likes, follows and members, but not saves, reposts, replies or votes.

## Probed and clean

- **G1, frontend rules:** no `fetch` to the backend from a component; the three hits are the GIF service, a local file and a passed-in function. Fixed colours appear only in the hidden leaderboard chart and the avatar shades.
- **G4, well covered:** the post visibility matrix, archive and 24-hour posts, For You ranking, private follow requests, reports, notices with blocks and mutes, own feeds, insights, account deletion, migrations run twice.
- **G5:** most tests use real Postgres and Redis. Fakes exist only for mail, sockets and storage. The one unfaithful input, the bcrypt code, is in the sign-up finding.
- **G6:** every test asserts something, except the leaderboard case above.
- **G9:** the profile records vet, type check, lint and build as passing. I did not rerun them.

## Not applicable

None. All of G1 to G11 were answered. For G10, there is no payment flow.
