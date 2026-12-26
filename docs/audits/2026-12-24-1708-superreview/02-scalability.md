# Scalability — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Summary

Growth breaks fan-out first: live events per group and notices per event. 11 findings after merging doubles: 3 high, 7 medium, 1 low.

## Findings

### S-01 — Timed jobs can lock up a server's whole write pool when `DB_MAX_CONNS` is 20 or less

- **Severity:** high · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `S7:backend/infrastructure/scheduler/scheduler.go:scheduler.runOnce`
- Probe: S7
- Anchor: `scheduler.runOnce`
- Evidence: backend/infrastructure/scheduler/scheduler.go:32-49, backend/infrastructure/scheduler/scheduler.go:53-69, backend/infrastructure/config/db.go:80-87, backend/cmd/bootstrap/database.go:35-45, backend/infrastructure/scheduler/jobs.go:15-61, docs/GOING_LIVE.md:11
- Cost: Every job holds one write connection in `runOnce`, then `Run` needs a second from the same pool.
  - The write pool is a third of `DB_MAX_CONNS`. At 20 it is 6. Six jobs fall due together at each full hour, and seven on a new database.
  - Scenario: GOING_LIVE.md says all servers together stay below 100, so five servers get 20 or less each. The first server to tick after the hour claims all six jobs. All six then wait for a connection that never comes.
  - Nothing ends the wait. The job context has no deadline, and line 56 switches off the idle-transaction timeout.
  - Every post, like and message on that server hangs, and `/health` answers 503 until a restart. It can repeat at any later hour.
  - The default of 40 gives 13 write connections, so it is safe.
- Complexity: 2j write connections needed for j jobs due together, j ≤ 7 → j + 1 with jobs run one after another
- Fix: Run the due jobs one after another in one goroutine per server, or give the scheduler its own small pool. Also refuse to start when the write pool is smaller than the jobs need.
- Guard: A scheduler test with `SetMaxOpenConns(2)` and seven due jobs that must finish within a few seconds.
- **Also seen by:** events, system design.

### S-02 — One community event can invite every student, and any invited person can notify them all again

- **Severity:** high · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `S3:backend/webapi/controller/community_event/community_event_controller.go:CommunityEventService.resolveInvitees`
- Probe: S3, S9
- Anchor: `CommunityEventService.resolveInvitees`, `CommunityEventService.AddComment`
- Evidence: backend/webapi/controller/community_event/community_event_controller.go:40-52, backend/application/usecase/community_event/community_event_service.go:75-96, backend/application/usecase/community_event/community_event_service.go:194-198, backend/application/usecase/community_event/community_event_service.go:318-346, backend/infrastructure/repository/community_event/community_event_repository.go:95-104, backend/infrastructure/repository/notification/notification_repository.go:41-55, backend/webapi/middleware/auth_middleware.go:35
- Cost: `invitee_user_ids` has no maximum. A public community may invite anyone who is not banned, and the creator of a community is its admin.
  - Scenario: a student invites 10,000 people. The request checks them one at a time, with at least one ban query each.
  - Any invited person then comments "@all". Each comment loads all invitees with user and profile, upserts 10,000 notices, and makes every online recipient ask for a new count.
  - The only limit is the general 240 writes a minute for each person. Opening the event also returns the full invitee list.
- Complexity: O(n) queries per create and O(n) upserts per "@all", n unbounded (10,000 students planned) → O(1) queries per create, n ≤ a fixed cap
- Fix: Cap invitees (groups already use 100), check them in one query, and page the invitee list. Let only admins use "@all", with a limit per event.
- Guard: A service test that one invitee over the cap is refused, and that "@all" from a normal invitee sends nothing.

### S-03 — One message in a busy group causes up to 10,000 live events, almost all without news

- **Severity:** high · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `S4:backend/webapi/controller/chat/chat_controller.go:ChatController.MarkRead`
- Probe: S4
- Anchor: `ChatController.MarkRead`
- Evidence: backend/webapi/controller/chat/chat_controller.go:208-219, backend/webapi/controller/chat/chat_controller.go:286-293, backend/application/usecase/chat/chat_service.go:233-247, backend/infrastructure/repository/chat_room/chat_room_repository.go:225-243, backend/infrastructure/repository/chat_room/chat_room_repository.go:400-404, frontend/components/chat/Conversation.tsx:217-222, frontend/components/chat/Messages.tsx:37-39, backend/infrastructure/socket/hub.go:20, backend/infrastructure/socket/hub.go:110-117
- Cost: Each open conversation marks a new message read, and each mark is sent to every member.
  - The group screen only shows "Read by everyone", which depends on `read_up_to`, the lowest position in the room. That moves only when the slowest reader reads.
  - Scenario: 100 people have the group open. One message gives about 99 read requests and 9,900 live events. Each request runs an update and at least two more queries on the write pool (13 connections).
  - A phone that falls 64 events behind is disconnected, then reloads its chats. That adds load at the worst moment.
- Complexity: O(m²) events per message, m ≤ 100 (backend/application/usecase/chat_room/chat_room_service.go:21) → O(m)
- Fix: In a group, send `message:read` to the room only when `read_up_to` changed. Otherwise send it only to the reader's own devices.
- Guard: A controller test with a fake hub: a read that does not move the lowest position reaches only the reader.
- **Also seen by:** performance.

### S-04 — Each notice makes every open app of the reader run the heavy count query

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `S4:backend/application/usecase/notification/notification_service.go:activityChanged`
- Probe: S4
- Anchor: `activityChanged`, `NotificationService.Send`
- Evidence: backend/application/usecase/notification/notification_service.go:29-38, backend/application/usecase/notification/notification_service.go:52-62, backend/infrastructure/repository/notification/notification_repository.go:99-128, backend/infrastructure/repository/notification/notification_repository.go:191-200, frontend/hooks/useActivity.ts:89-98, frontend/hooks/useActivity.ts:109-113, frontend/components/layout/NavLink.tsx:12, frontend/hooks/useLiveEvents.ts:265-266
- Cost: The navigation shows the count on every page, so every live notice triggers `CountNew`. It is not cached and checks up to 100 rows with many subqueries.
  - Scenario 1: a post gets 500 likes in a minute. All are one row in Activity, but each open tab of the author asks 500 times.
  - Scenario 2: a reminder or cancellation for an event with 1,000 people online sends one event, and 1,000 counts arrive at the same moment on 27 read connections.
- Complexity: O(e · c) count queries, e notices and c open tabs → O(c) per time window
- Fix: In `activityChanged`, wait a random 1 to 5 seconds and join all events in that time into one request.
- Guard: A frontend test that 50 events within a second cause one count request. No frontend tests exist yet.

### S-05 — Emails wait in line without an age, so an outage delays new sign-up codes behind dead ones

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `S6:backend/application/usecase/email/email_service.go:EmailService.StartWorker`
- Probe: S6
- Anchor: `EmailService.StartWorker`
- Evidence: backend/application/usecase/email/email_service.go:28-33, backend/application/usecase/email/email_service.go:48-87, backend/application/usecase/auth/auth_service.go:372-378, backend/application/usecase/verification/verification_service.go:128-140, backend/cmd/bootstrap/external.go:17, backend/cmd/bootstrap/server.go:92-102
- Cost: Codes expire after 10 minutes, but a queued email has no age and is still sent later. Login alerts use the same line.
  - Scenario: the mail server is down for an hour on opening day. The four workers of a server mostly sleep between tries, and the line grows. When mail works again, old codes and login alerts go first. New students get their code late, perhaps after it expired, and ask again, up to 3 times in 10 minutes.
  - An email that fails five times is dropped with only a log line. The minute log does not show how long the line is.
- Complexity: O(q) sends before a new code, q = emails waiting, unbounded → O(codes from the last 10 minutes)
- Fix: Store the queue time and skip codes older than 10 minutes. Put codes in their own list that is read first. Add the queue length to the minute log line.
- Guard: A worker test that an expired code is dropped and that a code is sent before a login alert.

### S-06 — Deleting an account keeps popular posts locked while it searches all messages

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `S8:backend/infrastructure/repository/user/account_deletion.go:UserRepository.DeleteAccount`
- Probe: S8
- Anchor: `UserRepository.DeleteAccount`
- Evidence: backend/infrastructure/repository/user/account_deletion.go:111-117, backend/infrastructure/repository/user/account_deletion.go:141, backend/infrastructure/repository/user/account_deletion.go:145-165, backend/infrastructure/migration/sql/0001_tables.sql:124-140, backend/infrastructure/migration/sql/0001_tables.sql:432-441, backend/infrastructure/repository/_shared/interaction_query.go:28-39, backend/infrastructure/config/db.go:19
- Cost: The code comment accepts that the search by sender is slow. It does not mention the locks, so this is worse than recorded.
  - The transaction first updates every post the person liked, saved, reposted or answered. Those rows stay locked until the last step, which deletes the user and searches `chats` and `notifications` without an index on the sender.
  - Scenario: the person liked the posts that are popular now, and there are millions of messages. Every like on those posts waits, holding one of 13 write connections. After 10 seconds it fails. Enough waiting likes stop all writes on that server.
- Complexity: locks held for O(c + n), c messages and n notices in the whole app → O(rows of this person)
- Fix: Add indexes on `chats(sender_id)` and `notifications(sender_user_id)` in a new migration.
- Guard: A migration test that every foreign key to `users` with `ON DELETE CASCADE` has an index that starts with that column.

### S-07 — Notices are kept forever

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `S5:backend/infrastructure/migration/sql/0001_tables.sql:table `notifications`
- Probe: S5
- Anchor: table `notifications`
- Evidence: backend/infrastructure/migration/sql/0001_tables.sql:432-441, backend/infrastructure/migration/sql/0011_activity.sql:34-37, backend/cmd/bootstrap/database.go:35-45, backend/infrastructure/scheduler/jobs.go:15-61
- Cost: No job deletes notices. Likes and reposts share one row per post, but each comment, mention, quote, follow and event notice stays until its reader or sender account is deleted.
  - Reading Activity stays fast because of its index. The table, its indexes and the backups keep growing.
  - It also makes the account deletion above slower every month.
  - I found no record that requires keeping old notices.
- Complexity: O(all notices ever) rows → O(notices of the kept period)
- Fix: Add a daily job that deletes notices older than a chosen period, for example 180 days, in parts like `SeenPosts`. Keep rows of open follow and community requests.
- Guard: A scheduler test with one old and one new notice. Only the new one stays.

### S-08 — After a restart, everyone reconnects within a quarter of a second

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `S4:frontend/lib/livesocket.ts:openLiveSocket`
- Probe: S4
- Anchor: `openLiveSocket`
- Evidence: frontend/lib/liveSocket.ts:9-10, frontend/lib/liveSocket.ts:42-62, frontend/hooks/useLiveEvents.ts:138-144, backend/infrastructure/socket/hub.go:131-140, backend/webapi/socket/socket.go:42-62
- Cost: The comment says the random wait stops everyone from returning at once. The first wait is only 250 to 500 ms.
  - Scenario: two servers run and one restarts for a new version. Its 500 students reconnect to the other within 250 ms. Each then reloads the unread chats, the activity count and any open chat, so 1,000 or more queries arrive together on 27 read connections.
  - With one server, each failed try also renews the session, so the refresh path gets the same wave when it comes back.
- Complexity: O(c) requests within 250 ms, c = connected people → O(c) spread over about 10 seconds
- Fix: After a connection that was open is lost, wait a random 0 to 10 seconds before the first try. Keep the instant reconnect for `online` and for returning to the tab.
- Guard: A unit test of the wait calculation with fixed random values.

### S-09 — Search and follow-list tag sets in Redis never shrink while people use the app

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `S5:backend/infrastructure/cache/cache.go:Cache.RegisterCacheKey`
- Probe: S5
- Anchor: `Cache.RegisterCacheKey`, `ExploreGlobalTag`, `FollowListGlobalTag`
- Evidence: backend/infrastructure/cache/cache.go:238-244, backend/infrastructure/cache/cache.go:495-507, backend/infrastructure/cache/cache.go:531-545, backend/infrastructure/repository/explore/explore_repository.go:20, backend/infrastructure/repository/explore/explore_repository.go:317-319, backend/infrastructure/repository/follow/follow_repository.go:463-464, backend/infrastructure/repository/follow/follow_repository.go:500-501, backend/infrastructure/repository/_shared/leaving.go:49-55, docker-compose.yml:25
- Cost: A search page lives one minute, but its key stays in `tag:explore:global`. Every new page renews that set for 48 hours, so it never expires while anyone searches.
  - Scenario: at 10,000 students with 20 different searches a day each (assumed), the set gains about 200,000 keys a day. They share 512 MB with sessions and the email queue.
  - One student who asks to delete their account, or logs in to keep it, then reads the whole set and deletes all its keys in single Redis commands. Redis runs one command at a time, so every session check waits.
- Complexity: O(s) memory and O(s) per invalidation, s = search pages since the last invalidation, unbounded → O(1) with a version number in the key
- Fix: Replace the two global tags with a version counter that is part of the key. `Incr` and `GetCounter` already exist. Raising it makes old pages unreachable, and they expire by themselves.
- Guard: A cache test that registering 10,000 expired keys leaves no large set behind.
- **Also seen by:** caching.

### S-10 — Everyone who opens the app updates the same popular post rows

- **Severity:** medium · **Effort:** M · **Confidence:** plausible · **Kind:** debt · **Status:** new
- **Fingerprint:** `S8:backend/infrastructure/repository/thread/feed_signals.go:threadCached.MarkSeen`
- Probe: S8
- Anchor: `threadCached.MarkSeen`
- Evidence: backend/infrastructure/repository/thread/feed_signals.go:20-59, frontend/lib/seenPosts.ts:9-10, frontend/lib/seenPosts.ts:28-37, backend/infrastructure/repository/thread/for_you.go:123-132, backend/infrastructure/config/db.go:80-84
- Cost: A first view adds 1 to `threads.view_count` and to one `post_views` row. The transaction keeps up to 50 post rows locked through another insert and the commit.
  - Scenario: 1,000 students open the app after a campus announcement. The popular posts are shared by all, so their view reports queue on the same rows. Each waiting report holds one of 13 write connections, and likes on those posts wait too.
- Complexity: O(v) updates on one row, v = first views of that post → O(1) per time window
- Fix: Keep the insert into `post_seen` in the request. Move both counters to a job that adds up new `post_seen` rows once a minute.
- Guard: A test with many viewers of the same post at once that checks the final count and that no request waits on a post row.
- Settle: Run 1,000 simultaneous `/threads/seen` calls with the same 20 posts, and read the "waited" number for the write pool in the minute log.

### S-11 — The cache of private photo links searches itself under one lock, and each server makes other links

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `S1:backend/infrastructure/storage/cos_client.go:COSStorage.GeneratePresignedURL`
- Probe: S1, S10
- Anchor: `COSStorage.GeneratePresignedURL`
- Evidence: backend/infrastructure/storage/cos_client.go:114-140, backend/application/usecase/storage/storage_service.go:105-107, backend/webapi/controller/chat/chat_controller.go:408-422
- Cost: Links live 24 hours. Each new link walks through all stored links while every other chat request waits.
  - Scenario: 50,000 chat photos were viewed in a day (assumed). Opening a chat with 40 new photos walks through 2 million entries.
  - With two servers, the same photo gets a different link from each, so the browser downloads it again.
- Complexity: O(n) per new link under one lock, n = photos linked in 24 hours → O(1)
- Fix: Keep the link in Redis with a time limit, like the other cached values. That removes the map and gives all servers the same link.
- Guard: A storage test that two clients with one cache return the same link.
- **Also seen by:** performance.
