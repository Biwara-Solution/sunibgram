# Performance — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Summary

The feed is bounded and mostly fast. The cost sits in lists that check one person at a time and in work done while someone waits. 10 findings after merging doubles: 1 high, 7 medium, 2 low.

## Findings

### P-01 — Following and My communities check post visibility on up to 21 posts per owner to return 20 posts

- **Severity:** high · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `P1:backend/infrastructure/repository/thread/thread_list.go:P1, P15. `threadCached.list`, the path for 500 owners or few`
- Anchor: P1, P15. `threadCached.list`, the path for 500 owners or fewer
- Evidence: `backend/infrastructure/repository/thread/thread_list.go:28`, `backend/infrastructure/repository/thread/thread_list.go:84-127`, `backend/infrastructure/repository/thread/thread_visibility.go:16-45`
- Cost: The visibility rules sit inside the per-owner LATERAL. With 500 followed people and about 20 posts each, one page checks up to about 10,000 posts, at roughly 8–10 EXISTS each. That repeats on every scroll, to return 20 posts. At 150 followed it is about 3,000 posts. This is the read most at odds with the 200 ms goal.
- Complexity: O(f·k) visibility checks → about O(k + hidden posts). f = owners (up to 500), k = 21. Index descents stay O(f).
- Fix: Take only `(created_at, thread_id)` per owner from the index. Merge and order those, then apply `onlyVisible` in order until 21 pass. If too many are hidden, continue from the last position. Keep the many-owners path.
- Guard: A benchmark or EXPLAIN test with 500 followed people, asserting how many rows reach the visibility filter.

### P-02 — Building a page of posts waits for independent reads in series

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `P6:backend/webapi/controller/_shared/posts.go:P6. `Posts.Items`, `GetChain`
- Anchor: P6. `Posts.Items`, `GetChain`
- Evidence: `backend/webapi/controller/_shared/posts.go:131-188`, `backend/application/usecase/thread/thread_service_query.go:145-169`, `backend/infrastructure/repository/insight/insight_repository.go:43-49`
- Cost: Quotes, photos, avatars with faculty, viewer flags and polls do not depend on each other but run in turn. A For You first page makes about 10–20 serial round trips (counted from code). All post lists pay this.
- Fix: Run the independent reads in an errgroup with a limit of 2 or 3, as the insights repository already does. Keep the limit low: the read pool has 27 connections by default.
- Guard: A test with delayed fakes, asserting that page time is near the slowest read and not the sum.

### P-03 — Sending a chat message holds the room lock while it loads display data

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `P5:backend/infrastructure/repository/chat/chat_repository.go:P5 (related; same database, no remote call). `ChatRepository`
- Anchor: P5 (related; same database, no remote call). `ChatRepository.Save`
- Evidence: `backend/infrastructure/repository/chat/chat_repository.go:28-32`, `backend/infrastructure/repository/chat/chat_repository.go:35-52`
- Cost: Up to 6 extra reads run inside the write transaction, after the `chat_rooms` row is locked. Senders in one busy group queue behind them, each holding one of 13 write connections.
- Fix: Commit the insert and the room update, then load the details.
- Guard: A test that the detail load runs after commit.

### P-04 — The For You pool reads every followed person, without a cap

- **Severity:** medium · **Effort:** S · **Confidence:** plausible · **Kind:** debt · **Status:** new
- **Fingerprint:** `P1:backend/infrastructure/repository/thread/for_you.go:P1. `forYouPoolSQL`
- Anchor: P1. `forYouPoolSQL`
- Evidence: `backend/infrastructure/repository/thread/for_you.go:63-64`, `backend/infrastructure/repository/thread/for_you.go:74-76`, `backend/infrastructure/repository/thread/for_you.go:82-84`, `backend/infrastructure/repository/thread/for_you.go:91-92`
- Cost: A person who follows 3,000 causes 3,000 index descents and up to 60,000 candidate rows per visit, for 300 kept. The "liked" source caps the same list at 500 (line 85). The pool is built once per visit, not on every scroll.
- Complexity: O(f) descents → O(min(f, 500)). f = followed people, thousands possible.
- Fix: Cap `follows` in this source. Choose who by recent interaction or recent posts, not at random, because this changes which posts can appear.
- Guard: Add a person who follows 3,000 to the feed tests.
- Settle: EXPLAIN (ANALYZE, BUFFERS) on a disposable database with 3,000 followed people and 200,000 posts.

### P-05 — The hourly cleanup of seen posts may read most of the table

- **Severity:** medium · **Effort:** S · **Confidence:** plausible · **Kind:** debt · **Status:** new
- **Fingerprint:** `P2:backend/infrastructure/scheduler/jobs.go:P2. `SeenPosts`, `idx_post_seen_at`
- Anchor: P2. `SeenPosts`, `idx_post_seen_at`
- Evidence: `backend/infrastructure/scheduler/jobs.go:36-47`, `backend/infrastructure/migration/sql/0005_feed_signals.sql:4-14`, `backend/infrastructure/repository/thread/feed_signals.go:31-34`, `backend/infrastructure/config/db.go:31-36`
- Cost: The index is BRIN, which helps when `seen_at` follows physical order. Repeat views rewrite `seen_at`, which mixes old and new rows. At an assumed 60 posts a day for 10,000 people, 30 days is about 18 million rows. If a batch exceeds the 10 s statement timeout, the job fails and the 30-day promise on the Privacy page is missed.
- Complexity: up to O(n) per batch → O(batch). n = `post_seen` rows, about 18 million under that assumption.
- Fix: If the plan confirms it, use a btree on `seen_at`, or partition by day. A btree adds cost to every mark-seen write, so measure both.
- Guard: Alert when "delete old seen posts" fails.
- Settle: Load about 18 million rows with realistic updates and EXPLAIN the delete on PostgreSQL 16.
- **Also seen by:** database.

### P-06 — Checks on a list of people run one person at a time

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `P1:backend/application/usecase/chat_room/chat_room_service.go:P1. `checkNewMembers`, `AddMemberToGroup`, `resolveInvitees`
- Anchor: P1. `checkNewMembers`, `AddMemberToGroup`, `resolveInvitees`, `ShareService.SendToUsers`
- Evidence: `backend/application/usecase/chat_room/chat_room_service.go:114-122`, `backend/application/usecase/chat_room/chat_room_service.go:143-149`, `backend/infrastructure/repository/user_block/user_block_repository.go:71-88`, `backend/infrastructure/repository/chat_room/chat_room_repository.go:251-268`, `backend/application/usecase/community_event/community_event_service.go:76-94`, `backend/application/usecase/share/share_service.go:108-125`
- Cost: Adding 99 people with a cold cache runs up to 99 membership queries and 99 block checks. Each block check is a Redis GET, a query and a SET, so about 400 serial round trips. Event invites do two lookups per person, and `resolveInvitees` has no limit on the list. A share to 20 people runs the full room and send path 20 times in series.
- Complexity: O(n) round trips → O(1) for groups and invites. n is up to 99 for groups; invites are not capped in `resolveInvitees`.
- Fix: Add one `IN` query each for blocks, room membership, community membership and bans. `FindByIDs` already exists for users. Cap invitees. For shares, batch the block check and leave the sends as they are.
- Guard: A query-count test for adding 50 people to a group.

### P-07 — Deleting a group deletes its files one by one while the person waits

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `P6:backend/application/usecase/chat_room/chat_room_service.go:P6. `ChatRoomService.DeleteGroup`, `DELETE` on a group`
- Anchor: P6. `ChatRoomService.DeleteGroup`, `DELETE` on a group
- Evidence: `backend/application/usecase/chat_room/chat_room_service.go:279-293`, `backend/application/usecase/storage/storage_service.go:96-103`, `backend/infrastructure/storage/cos_client.go:103-112`, `backend/webapi/controller/chat_room/chat_room_controller.go:225-228`
- Cost: One storage call per file, in series, before the answer and before members get `room:removed`. At an assumed 30 ms per call, 2,000 photos take about a minute. The group's photo count has no limit.
- Complexity: O(p) serial remote calls on the request → O(1) on the request. p = files in the group, unbounded.
- Fix: Answer after the database change and delete the files in a retryable background job with limited parallelism. Keep the names until the delete succeeds, so no file is orphaned.
- Guard: A test with a slow fake storage, asserting that the request does not wait for every file.

### P-08 — The people widget on the desktop side panel aggregates friends of friends

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `P3:backend/infrastructure/repository/explore/explore_repository.go:P3. `FindMutualSuggestions`, `useSuggestedPeoplePreview`
- Anchor: P3. `FindMutualSuggestions`, `useSuggestedPeoplePreview`
- Evidence: `backend/infrastructure/repository/explore/explore_repository.go:195-229`, `backend/application/usecase/explore/explore_service.go:65-84`, `frontend/hooks/useExplore.ts:38-49`, `frontend/components/layout/RightPanel.tsx:27-35`
- Cost: It joins everyone followed by everyone you follow, then groups them to show 3 people. At 150 × 150 that is 22,500 rows; at 2,000 × 150 it is 300,000. The server cache lasts 60 s per person, but the client asks again only after 5 minutes. So most desktop visits miss the cache.
- Complexity: O(f·g) → O(F·g). f = people you follow (thousands possible), g = people each of them follows, F = a cap such as 200.
- Fix: Cap the first hop at the newest 200 or so follows, group by id only and join profile fields after the limit. Keep the widget result for longer than the client's 5 minutes.
- Guard: A test that a person who follows 3,000 reads only the capped first hop.

### P-09 — The list of who liked a post reads all its likes for every page

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `P12:backend/infrastructure/repository/thread/reactions.go:P12, P14. The reactions list`
- Anchor: P12, P14. The reactions list
- Evidence: `backend/infrastructure/repository/thread/reactions.go:13-36`
- Cost: Each page gathers and groups every like and repost, then skips with OFFSET. A post with 5,000 likes reads all 5,000 per page. New likes while scrolling can repeat or skip people.
- Complexity: O(l) per page → O(page). l = reactions on the post, at most about 10,000 students.
- Fix: Page by `(created_at, user_id)` with the cursor helper that other lists use.
- Guard: A test that a new like between two pages repeats nobody.

### P-10 — A profile page makes about 11 reads in series

- **Severity:** low · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `P6:backend/application/usecase/user_profile/user_profile_service.go:P6. `UserProfileService.GetProfile`
- Anchor: P6. `UserProfileService.GetProfile`
- Evidence: `backend/application/usecase/user_profile/user_profile_service.go:307-398`
- Cost: User, counts, profile, faculty, follow, two block checks, followers, mutual names, mute, privacy and latest post run in turn. Some hit Redis. At an assumed 1–2 ms each this is about 10–25 ms, inside the goal.
- Fix: Read follow, block and mute in both directions with one query. Do it when this file next changes.
- Guard: A query-count test for a profile with a cold cache.

## Noted, lower value

- P1: a page with polls makes one Redis round trip per poll to register a tag. `backend/infrastructure/repository/thread_poll/thread_poll_repository.go:202-205`
- P1: `RegisterCacheKeyMany` makes one round trip per tag. `backend/infrastructure/cache/cache.go:513-523`
- P1: follow lists check blocks one person at a time, up to 100 per page. `backend/application/usecase/follow/follow_service.go:172-187`
- P1: mentions are looked up one name at a time, in the background. `backend/application/helper/notification_helper.go:67-78`
- P1: chat upload saves one row per file. `backend/application/usecase/chat_media/chat_media_service.go:60-67`
- P1: deleting or editing a message loads it twice. `backend/webapi/controller/chat/chat_controller.go:144-151`, `backend/webapi/controller/chat/chat_controller.go:179-186`
- P3: each typing event runs 2–3 queries. `backend/webapi/socket/socket.go:101-128`
- P3: people search counts mutual follows for each result row, cached 60 s. `backend/infrastructure/repository/explore/explore_repository.go:80-82`
- P4: event invitees load as full users and profiles, with no limit. `backend/infrastructure/repository/community_event/community_event_repository.go:95-104`
- P12: community events use OFFSET and a computed order; few rows per community. `backend/infrastructure/repository/community_event/community_event_repository.go:47-53`
- P13: `LOWER(users.email)` in mention search cannot use the plain email index; about 10,000 rows. `backend/infrastructure/repository/follow/follow_repository.go:283`
- P17: photo resizing runs on the upload request, 4 at a time. `backend/application/usecase/storage/small_copies.go:65-89`
- Scalability: the first view of a post updates its `threads` row, so hot posts contend. `backend/infrastructure/repository/thread/feed_signals.go:45-46`
- Caching: the global search tag set refreshes its lifetime on every add, so it can keep growing. `backend/infrastructure/repository/explore/explore_repository.go:317-319`

## Probed and clean

- P5: no storage, email or HTTP call inside a transaction in the paths opened. The scheduler holds one transaction open during a job on purpose (`backend/infrastructure/scheduler/scheduler.go:51-70`).
- P8: nothing to report in the files opened.
- P9: storage, email and socket clients are built once at start (`backend/cmd/bootstrap/external.go:25-31`).
- P12: posts, rooms, messages and activity page by cursor. Exceptions are listed above.
- P16: existence checks in the paths opened are small key lookups.
- Insights: parallel, limited to 3, and bounded by one author (`backend/infrastructure/repository/insight/insight_repository.go:31-88`).
- Mark-seen client: sent every 10 s, up to 50 posts, each post once per 30 minutes (`frontend/lib/seenPosts.ts:8-10`).
- New-post count: polled every 3 minutes, not in the background (`frontend/hooks/useFeedNewCount.ts:7-21`).

## Not applicable

- P10, P11: retired.
