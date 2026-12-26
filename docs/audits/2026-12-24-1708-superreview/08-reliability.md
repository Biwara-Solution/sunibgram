# Reliability — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Summary

10 findings after merging doubles: 5 high, 5 medium.

## Findings

### R-01 — Deleting a post leaves its poll pictures, and often its photos, on the public address

- **Severity:** high · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `R10:backend/webapi/controller/thread/thread_controller.go:ThreadController.Delete`
- **Checked live:** reproduced on all five paths.
- Anchor: `ThreadController.Delete`, `ReportService.RemovePost`, `ThreadService.RemoveFromCommunity`
- Evidence: backend/webapi/controller/thread/thread_controller.go:322-327, backend/infrastructure/migration/sql/0001_tables.sql:496-501, backend/infrastructure/migration/sql/0001_tables.sql:511-532, backend/infrastructure/repository/thread_poll/thread_poll_repository.go:304-311, backend/infrastructure/repository/thread_media/thread_media_repository.go:47-64, backend/application/usecase/thread_media/thread_media_service.go:198-208, backend/application/usecase/report/report_service.go:146-153, backend/application/usecase/thread/thread_service_command.go:304-320
- Cost: R10.
  - The post row goes first, and `ON DELETE CASCADE` removes its media and poll rows. The controller then asks those tables for the file names.
  - Polls: the row is already gone, so the function returns no options and no picture is ever deleted.
  - Photos: names are found only when `thread:media:&lt;id&gt;:list` is still in Redis. With a cold cache or Redis down, nothing is deleted.
  - An admin removing a reported post, or a community admin removing one, does not call the file cleanup at all.
  - Scenario: a student reports a harmful photo and an admin removes the post. The picture still opens for anyone with the link, and no row records that it exists.
- Fix: collect media and poll object names inside `threadRepo.Delete` before the row goes, return them, and delete the files in the one service method all three callers use.
- Guard: database test: delete a post with one photo and one poll picture, empty cache, assert a fake storage received both names. Repeat for `RemovePost`.
- **Also seen by:** cost, operability, records and drift, structure.

### R-02 — A failed avatar or banner upload destroys the old picture and leaves the profile pointing at it

- **Severity:** high · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `R10:backend/application/usecase/user_profile/user_profile_service.go:UserProfileService.UpsertProfile`
- **Checked live:** reproduced with a bio that is too long.
- Anchor: `UserProfileService.UpsertProfile`
- Evidence: backend/application/usecase/user_profile/user_profile_service.go:95-104, backend/application/usecase/user_profile/user_profile_service.go:111-120, backend/application/usecase/user_profile/user_profile_service.go:132-134, backend/application/usecase/user_profile/user_profile_service.go:235-249
- Cost: R10.
  - The old file is deleted before the new one is uploaded and before the row is saved.
  - Scenario: a student changes their avatar, the delete works, the upload fails or the server stops. The row still names the deleted file, so the avatar is broken everywhere until they upload again.
  - If the row save fails, the new file is orphaned too. Clearing an avatar has the same order.
  - `EventService.save` (backend/application/usecase/event/event_service.go:104-127) already does it in the right order.
- Fix: upload, save the row, then delete the old file. Delete the new file when the save fails.
- Guard: service test with a storage fake that fails uploads: old file still present, row unchanged. Same idea as `TestFailedUploadKeepsTheOldPhoto`.
- **Also seen by:** structure, tests and guards.

### R-03 — Profile saves write every column from an old copy, so edits undo each other and a failed read wipes the profile

- **Severity:** high · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `R8:backend/application/usecase/user_profile/user_profile_service.go:UserProfileService.UpsertProfile`
- Anchor: `UserProfileService.UpsertProfile` / `UserProfileRepository.Upsert`
- Evidence: backend/application/usecase/user_profile/user_profile_service.go:86-89, backend/application/usecase/user_profile/user_profile_service.go:233-250, backend/application/usecase/user_profile/user_profile_service.go:258-265, backend/infrastructure/repository/user_profile/user_profile_repository.go:34-53, backend/infrastructure/repository/user_profile/user_profile_repository.go:60-76
- Cost: R8, R1.
  - Lost update: `FindByUserID` may answer from Redis, and `Upsert` writes avatar, banner, bio, gender and birthday together. A student uploads an avatar (seconds) on a laptop and saves a bio on the phone meanwhile. The avatar save writes the old bio back.
  - In the other order, the bio save restores the avatar name whose file was just deleted.
  - Wipe: line 86 drops the read error. If that read times out and the write works, the code treats the profile as new, and `ON CONFLICT DO UPDATE` writes empty avatar, banner, gender and birthday over the real ones.
- Fix: update only the columns that were sent. Treat only `gorm.ErrRecordNotFound` as "no profile" and return any other error.
- Guard: database test: two interleaved saves of different fields keep both. Service test: a read error returns an error and writes nothing.
- **Also seen by:** caching.

### R-04 — Creating a post is several separate writes, so a failure leaves a live post without its photos or poll

- **Severity:** high · **Effort:** M · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `R10:backend/webapi/controller/thread/thread_controller.go:ThreadController.Create`
- **Checked live:** reproduced with a long hashtag: 500, and the post was saved.
- Anchor: `ThreadController.Create`, `ThreadService.Create`
- Evidence: backend/webapi/controller/thread/thread_controller.go:81-99, backend/webapi/controller/community/community_thread_controller.go:144-162, backend/application/usecase/thread/thread_service_command.go:139-150, backend/infrastructure/repository/thread/thread_repository_write.go:25-43, backend/infrastructure/repository/hashtag/hashtag_repository.go:42-54, backend/application/helper/hashtag_extractor.go:10-27, backend/webapi/controller/chat/chat_controller.go:82-94
- Cost: R10, R5, R1.
  - The post commits first. Event link, hashtags, photos and poll follow, each on its own.
  - An error in the event link or hashtags returns to the controller, which deletes nothing. The student sees an error, the post is live without photos or poll, and a retry makes a second one.
  - Real trigger: hashtags are upserted in text order with `DO UPDATE`, which locks rows. Two students posting `#a #b` and `#b #a` at once can deadlock, and Postgres aborts one.
  - Photos upload after the post is visible, so followers can load it empty. If the server is killed mid-upload, it stays empty forever.
  - Mentions and reply notices are sent before an upload failure deletes the post. Compensation errors are thrown away.
  - Chat messages with files have the same order.
- Fix: upload files first, then insert post, event link, hashtags, media and poll in one transaction, then notify. Sort hashtag names before the upsert.
- Guard: database test: a failing hashtag or media insert leaves no `threads` row. Second test: two upserts with reversed tag order run in parallel without error.
- **Also seen by:** database.

### R-05 — A deploy cancels the requests it promises to finish

- **Severity:** high · **Effort:** M · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `R12:backend/cmd/bootstrap/server.go:bootstrap.Serve`
- Anchor: `bootstrap.Serve`
- Evidence: backend/cmd/bootstrap/server.go:159-169, backend/cmd/main.go:29-32, backend/webapi/controller/thread/thread_controller.go:81-88, backend/application/usecase/thread/thread_service_command.go:139-144
- Cost: R12.
  - Handlers pass `ctx.Context()`, the fasthttp request, as the context. fasthttp closes `Done()` for every request at the start of shutdown, before it waits for them (source: github.com/valyala/fasthttp@v1.56.0/server.go, `ShutdownWithContext` closes `s.done` before the wait loop; `RequestCtx.Done` returns that channel).
  - Scenario: a student posts with photos while a new version starts. The post row is saved (that write has no context), then the hashtag write or upload is cancelled. The student gets an error and a bare post is live. The file cleanup uses the same cancelled context, so uploaded files can stay behind.
  - After 20 seconds `log.Fatal` also skips `emailsSent()`, although uploads may take 3 minutes.
- Fix: give handlers a context that shutdown does not cancel, with its own deadline, set once in middleware. On a shutdown timeout, log and still wait for the email workers.
- Guard: test: a handler blocks on its context, shutdown starts, and the context must still be alive until the handler returns.

### R-06 — A token refresh that runs during sign-out brings the session back

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `R8:backend/application/usecase/auth/auth_service.go:AuthService.RefreshToken`
- Anchor: `AuthService.RefreshToken`
- Evidence: backend/application/usecase/auth/auth_service.go:425-447, backend/application/usecase/auth/auth_service.go:458-469, backend/application/usecase/auth/auth_service.go:329-332
- Cost: R8.
  - Refresh reads the session key, queries the user, then writes the key again without checking that it still exists.
  - Scenario: a student resets the password while the other device is refreshing. The key is deleted between the read and the write, and the write recreates it with a full lifetime. That device stays signed in.
- Fix: extend the key only if it exists (`SET ... XX` or `EXPIRE`), and answer revoked when it does not.
- Guard: test that deletes the key between the read and the write, through a user repository fake, and expects `ErrSessionRevoked`.

### R-07 — Saving an event writes back an old status and can undo an admin's decision or a cancellation

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `R6:backend/application/usecase/event/event_service.go:eventRepository.Update`
- Anchor: `eventRepository.Update`
- Evidence: backend/application/usecase/event/event_service.go:141-159, backend/application/usecase/event/event_service.go:104-117, backend/infrastructure/repository/event/event_repository.go:139-152, backend/infrastructure/repository/event/event_repository.go:163-184
- Cost: R6.
  - The status is read first, files upload for seconds, and then `status` is written with no condition on the old value.
  - Scenario: an organiser saves a new banner for an approved unofficial event. Meanwhile an admin asks for changes, or the organiser cancels in another tab and guests are told. The save sets the event back to approved.
  - Admin approval has the opposite gap: it checks only the status, so it can approve text edited after the admin opened it.
- Fix: add `WHERE status = &lt;status read&gt;` to the update and answer "event changed, open it again" on zero rows. Send `updated_at` with an approval and check it.
- Guard: extend `TestReview`: change the status between read and update, and expect no write.

### R-08 — Storage calls have no time limit, and one hung call can stop the account deletion job

- **Severity:** medium · **Effort:** S · **Confidence:** plausible · **Kind:** defect · **Status:** new
- **Fingerprint:** `R2:backend/infrastructure/storage/cos_client.go:NewCOSClient`
- Anchor: `NewCOSClient`
- Evidence: backend/infrastructure/storage/cos_client.go:48-55, backend/infrastructure/storage/cos_client.go:85-107, backend/infrastructure/scheduler/scheduler.go:32-70, backend/application/usecase/auth/delete_account.go:48-79
- Cost: R2, R9.
  - The client is built without an HTTP timeout. The SDK default sets limits for connecting and TLS only, with no response or total limit (source: github.com/aws/aws-sdk-go-v2@v1.41.7/aws/transport/http/client.go, `defaultHTTPTransport`; `clientTimeout` stays zero unless `WithTimeout` is called). Request and job contexts have no deadline either.
  - Scenario: Tencent accepts a connection and never answers. The student's upload hangs. In the deletion job, the call holds the job lock and an open transaction with its idle limit switched off, so no server can run the job and accounts past their date are not deleted.
- Fix: set a client timeout longer than the largest allowed upload, a short deadline for deletes, and a deadline per scheduler job.
- Guard: test with a local server that accepts and never answers: `Delete` returns within its limit.
- Settle: point the client at such a server and time the call.

### R-09 — Two requests that open a new profile at the same time give one of them an error

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `R1:backend/infrastructure/repository/follow/follow_repository.go:GetUserStat`
- **Checked live:** seen on the test server, with the database error in its log.
- Anchor: `GetUserStat` in `backend/infrastructure/repository/follow/follow_repository.go`
- Evidence: `backend/infrastructure/repository/follow/follow_repository.go:425`
- Cost: both requests see no `user_stats` row and both insert it. The second gets 500 "internal error". Found by the live test run, not by a reading agent.
- Fix: insert with `ON CONFLICT DO NOTHING`, or read a missing row as zero.
- Guard: a repository test that reads the stats of a new person from two goroutines.

### R-10 — A lost answer makes "send again" create a second message, and one hung request blocks the chat

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `R4:frontend/hooks/chat/usesendmessage.ts:useSendMessage`
- Anchor: `useSendMessage` / `ChatController.Send`
- Evidence: frontend/hooks/chat/useSendMessage.ts:24-47, frontend/hooks/chat/useSendMessage.ts:64, frontend/lib/api.ts:12-24, frontend/hooks/useCreatePost.ts:32-58, backend/webapi/controller/chat/chat_controller.go:82-99, backend/webapi/controller/thread/thread_controller.go:81
- Cost: R4, R2.
  - No key identifies a message or a post, so the server cannot recognise a repeat.
  - Scenario: a student on weak campus wifi sends a message. It is saved, but the answer is lost. The app shows "Not sent", they tap send again, and the room gets it twice. New posts behave the same.
  - `fetch` has no time limit, and messages of one room wait for each other. One stalled request holds back every later message until the browser gives up.
- Fix: send a client-made id per message and post, store it under a unique index per sender, and return the existing row on a repeat. Add an abort time to requests without files.
- Guard: database test: the same client id twice gives one row and the same answer.

## Noted, lower value

- backend/infrastructure/repository/thread_poll/thread_poll_repository.go:223-244 — R8: vote read without a lock; two quick switches both lower the old option and raise two new ones, so counts stay wrong. Use `FOR UPDATE`. Same at 281-300. The count drift belongs to Database.
- backend/infrastructure/scheduler/scheduler.go:34-47 — R1: no `recover` in the job goroutine; a panic in one job stops the whole server.
- backend/application/usecase/report/report_service.go:146-153 — R10: post deleted, then reports closed in a second write; if that fails the reports stay pending, a retry says "thread not found", and the author is never told.
- backend/application/usecase/chat_room/chat_room_service.go:88-95 — R10: group, creator and members are three writes; a failure leaves a half group and a retry makes another.
- backend/application/usecase/community_event/community_event_service.go:188-197 — R10: event saved, then invitees; a failure reports an error and a retry duplicates the event.
- backend/application/usecase/community_event/community_event_service.go:312-315 — R10: banner deleted before the event row.
- backend/infrastructure/repository/chat_room/chat_room_repository.go:318-333 — R10, R1: member removal and count are not in one transaction, and the count error is dropped.
- backend/infrastructure/repository/chat_room/chat_room_repository.go:251-268 — R1: a database error becomes "not a member", so the student sees "forbidden".
- backend/infrastructure/repository/chat_room/chat_room_repository.go:445-455 — R8, R4: mute is a flip, not a set; a double tap or retry ends in the wrong state.
- backend/application/usecase/chat_room/chat_room_service.go:141-156 — R8: the 100-member limit uses a cached count, so parallel adds can pass it.
- backend/infrastructure/repository/user_block/user_block_repository.go:47-49 — R1: any database error is reported as "already blocked", so a student believes a failed block worked. Unblock at 56-59 reports "not blocked".
- backend/application/usecase/thread/thread_service_command.go:221-224 — R1: every read error becomes "thread not found"; same habit in auth_service.go:283-286, where an outage reads as "otp not verified".
- backend/application/usecase/feedback_media/feedback_media_service.go:98-104 — R10: when one of several files fails, the ones already uploaded are never deleted; same after a failed `SaveAll` at 47-49.
- backend/application/usecase/community/community_service.go:100-127 — R10: a new banner is not cleaned up when the transaction fails; same in the update at 185-224.
- backend/application/usecase/chat_room/chat_room_service.go:190-200 — R10: the old group avatar file is never deleted.
- backend/application/helper/notification_helper.go:25-40 — R7, R12: goroutines waiting for the 8 slots are unlimited, and notices in progress are lost at shutdown.
- backend/application/usecase/email/email_service.go:73-82 — R3: any 5xx answer, a wrong mail password included, drops the mail at once; retry waits sleep inside the 4 workers, so sign-up codes can arrive after their 10 minutes. Hand off to Events, with the loss after `BLPop`.
- backend/application/usecase/report/report_service.go:77-80 — R8: duplicate report check, then insert.
- backend/webapi/middleware/auth_middleware.go:97-101 — R11: optional sign-in treats a Redis error as signed out.
- frontend/hooks/chat/useVotePoll.ts:32-43 — R8: rapid votes go out in parallel, and a failure restores the copy from the last render.
- frontend/hooks/chat/useReactToMessage.ts:47-57 — R10: changing a reaction removes the old one, then adds the new; if the add fails, both are gone.
