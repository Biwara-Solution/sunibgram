# Events — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Summary

7 findings after merging doubles: 5 medium, 2 low.

## Findings

### E-01 — A live connection opened again after a visit to `/admin` or `/about` never loads what it missed

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `E8:frontend/lib/livesocket.ts:openLiveSocket`
- Probe: E8
- Anchor: `openLiveSocket` (`openedBefore`)
- Evidence:
  - frontend/lib/liveSocket.ts:28-48 (`openedBefore` starts as false on each call; the first open skips `onReturn`)
  - frontend/components/layout/MainWrapper.tsx:33-43 (`LiveEvents` is not mounted on `/about` and `/admin`)
  - frontend/hooks/useLiveEvents.ts:52-61
  - frontend/hooks/chat/useUnreadChats.ts:11-16 and frontend/hooks/useActivity.ts:66-71 (`staleTime: Infinity`)
  - frontend/hooks/chat/useChatMessages.ts:18-20
  - frontend/components/admin/Frame.tsx:77 (link back to the app)
- Cost:
  - An admin works in `/admin` for three minutes and gets two messages and a notice. Back in the app, the Messages badge and the Activity number still show the old counts.
  - They stay wrong until the next live event of that kind, a reconnect or a reload.
  - The same gap exists at app start, when the first connection attempt fails while the counts have already loaded.
- Fix: Call `onReturn` on every open, the first included. The cost is one extra load of the active chat and activity queries at start.
- Guard: A test of `openLiveSocket` with a fake WebSocket: close, call it again, expect `onReturn`. The frontend has no tests today.

### E-02 — A shutdown that passes 20 seconds skips the wait for emails being sent

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `E1:backend/cmd/main.go:main`
- Probe: E1
- Anchor: `main`
- Evidence:
  - backend/cmd/main.go:27-32 (`log.Fatal` on any error from `Serve`, before `emailsSent()`)
  - backend/cmd/bootstrap/server.go:166-168
  - backend/application/usecase/email/email_service.go:53-55, 78-85
- Cost:
  - One request that outlasts 20 seconds makes `ShutdownWithTimeout` return an error, and the process exits at once.
  - An email already taken from Redis but not yet sent, or waiting for its retry, is lost. For a sign-up code the student sees "sent" and gets nothing.
  - backend/CLAUDE.md promises that the emails being sent are finished.
- Fix: Log the error, call `emailsSent()`, then exit with code 1.
- Guard: A test where `Serve` returns an error and the wait function must still run.
- **Also seen by:** infrastructure.

### E-03 — Notices exist only in memory, so a stop or one database error loses them

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `E1:backend/application/helper/notification_helper.go:inBackground`
- Probe: E1
- Anchor: `inBackground`
- Evidence:
  - backend/application/helper/notification_helper.go:25-40 (goroutine, eight at once, error only logged)
  - backend/cmd/main.go:29-32 (waits for emails, not for notices)
  - backend/application/usecase/event/event_service.go:170-174
  - backend/application/usecase/auth/delete_account.go:34-41
- Cost:
  - An organiser cancels an event while a deploy stops the server. The cancellation is committed, the process exits, and nobody who joined gets the notice.
  - Nothing retries it. Likes and follows lose theirs the same way.
  - One failed insert during a short database fault has the same result without a restart.
- Fix: Write event, account and report notices in the transaction of the change, and send only the live signal afterwards. For the rest, add a `WaitGroup` that `main` waits for after `Serve`.
- Guard: A test that starts a slow notice, stops, and expects the row to exist.

### E-04 — A signed-out session can keep its live connection, because access is checked only at connect

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `E5:backend/webapi/socket/socket.go:Hub.EndSessions`
- Probe: E5 (name it for `/security-review`)
- Anchor: `Hub.EndSessions`, `revokeSessions`
- Evidence:
  - backend/webapi/socket/socket.go:64-77, 169-191 (session read once)
  - backend/application/usecase/auth/auth_service.go:323-334 (returns silently when Redis fails)
  - backend/application/usecase/auth/auth_service.go:458-468 (`Logout` closes the connection before it deletes the session)
  - backend/infrastructure/socket/hub.go:99-105 (a failed publish is only logged)
  - docs/GOING_LIVE.md:71 (closing an account by SQL ends no session)
- Cost:
  - Someone resets their password because a stranger is signed in, while Redis does not answer. The app reports success, no session is revoked, and the stranger's open connection keeps receiving new private messages.
  - With more than one server, a lost publish does the same even when the session itself was deleted.
  - A rule-breaker closed by SQL keeps receiving messages until the job deletes the account.
- Fix: In the 25-second ping of `write`, check the session key again and close on a real miss. Return or retry the Redis error in `revokeSessions`. Delete the session before `EndSessions` in `Logout`.
- Guard: A socket test that deletes the session key without `EndSessions` and expects the connection to close.

### E-05 — A photo message is visible before its files exist, and arrives below newer messages

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `E3:backend/webapi/controller/chat/chat_controller.go:ChatController.Send`
- Probe: E3
- Anchor: `ChatController.Send`
- Evidence:
  - backend/webapi/controller/chat/chat_controller.go:82-97 (saves, uploads, then sends the event; deletes the row on failure without an event)
  - backend/infrastructure/repository/chat/chat_repository.go:35-51
  - backend/infrastructure/repository/chat_room/chat_room_repository.go:225-230
  - frontend/hooks/chat/chatCache.ts:68-76 (adds in order of arrival, not by `chat_id`)
- Cost:
  - Ana sends a video (id 10) that uploads for eight seconds. Budi writes "ok" (id 11) and Citra reads it.
  - Citra's read position is now 11, so message 10 counts as read before it reached her. If she left the room, a reload removes its unread mark.
  - Open conversations show 10 after 11 until they load again.
  - Anyone who opens the room during the upload sees an empty message. If the upload fails, it stays on their screen until the next load.
- Fix: Upload first, then save the message and its media in one transaction, then send the event. In `addMessage`, insert by `chat_id`.
- Guard: A controller test with a failing upload that expects no row at any moment, and a cache test for two messages that arrive out of order.

### E-06 — A panic in a timed job or an email worker stops the whole server

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `E10:backend/infrastructure/scheduler/scheduler.go:scheduler.Start`
- Probe: E10, E4
- Anchor: `scheduler.Start`, `StartEmailWorkers`
- Evidence:
  - backend/infrastructure/scheduler/scheduler.go:34-47
  - backend/cmd/bootstrap/external.go:36-42
  - backend/application/helper/notification_helper.go:30-35 (notices do recover)
- Cost: One bad row that makes a job panic ends the process for everyone online. The claim is undone, so the job runs again at the next start and can stop the server again. I found no input that panics today.
- Fix: Recover inside `runOnce` and return it as an error. Recover for each email in the worker.
- Guard: A `runOnce` test with a job that panics.

### E-07 — A late leaderboard run saves the wrong seven days under last week's date

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `E10:backend/infrastructure/scheduler/leaderboard.go:Leaderboard`
- Probe: E10
- Anchor: `Leaderboard`
- Evidence:
  - backend/infrastructure/scheduler/leaderboard.go:12-23
  - backend/infrastructure/repository/trending_user/trending_user_repository.go:61-69 (always `now() - 7 days`; file name taken from the package listing)
- Cost: If the server is down from Sunday evening to Wednesday, the snapshot for last week leaves out its Monday to Wednesday and counts this week's. The page is hidden on purpose, but the job runs and the stored history cannot be corrected later.
- Fix: Pass the start and end of the week to the query.
- Guard: A test that runs the job on a Wednesday and expects only last week's likes.

## Noted, lower value

- E3: while one tab is sending, the same person's message from another device is not added to that room until it loads again. frontend/hooks/useLiveEvents.ts:147-150
- E3: `read_up_to` is overwritten without a maximum, so two read events in the wrong order move "Read" backwards until the next load. frontend/hooks/chat/chatCache.ts:92-97
- E3: editing a message does not change the copy quoted in replies on open screens. frontend/hooks/useLiveEvents.ts:70-78
- E8: with several servers, events published while one server's Redis subscription reconnects are lost, and its clients are not told to reload. backend/infrastructure/cache/cache.go:127-142
- E8: a reconnect reloads chat and activity, but not what `follow_accepted` and `community_accepted` refresh. frontend/hooks/useLiveEvents.ts:56-59, 181-188
- E4: an email worker sleeps up to 16 seconds with a failing email, so four failing addresses hold up everyone's codes. backend/application/usecase/email/email_service.go:78-82
- E4: an email popped just before a crash is lost, because `BLPop` keeps no copy. backend/infrastructure/cache/cache.go:100-109
- E10: a failed job is only logged and tried every minute, so a file that can never be deleted blocks that account's deletion unseen. backend/infrastructure/scheduler/scheduler.go:38-40

## Probed and clean

- E1 — chat events are sent after the commit. A lost live event is recovered from the database on reconnect.
- E3 — jobs are safe to repeat: reminders use `reminded_for`, notices use conflict keys, account deletion checks `delete_after` under a lock, the leaderboard upserts.
- E5 — the app can send only typing events, and `TypingAudience` checks membership and blocks. Recipients come from `MemberIDs` on the write database, so someone removed gets nothing.
- E5 — a shared post is not sent in the event; the app loads it with the privacy rules (`share_service.go:122-123`).
- E6 — event names and the fields the frontend reads were compared for chat, room, typing, profile and notification events. They agree.
- E10 — one server runs each period, a failed run is undone, and `Weekly` uses campus time. Tests cover all three.
- Rule probes — no ticker outside the scheduler for jobs, one live connection, slow connections closed at 64, notices sent after the save, `email:` kept by the admin cache button.

## Not applicable

- E2 — no outbox table and no change-data capture.
- E7 — no event-built read model. `feed_score` is recalculated every minute from the counters; rebuilding the counters belongs to Database.
- E9 — no webhooks received.
- E11 — no search index, warehouse or mirror; search runs in PostgreSQL.
