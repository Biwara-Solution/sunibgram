# Caching — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Summary

9 findings after merging doubles: 6 medium, 3 low.

## Findings

### C-01 — The username history of a deleted account stays public from the cache for up to 30 days

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `C2:backend/infrastructure/repository/profile_field_change/profile_field_change_repository.go:ProfileFieldChangeRepository.HistoryByUserField`
- Probe: C2, C10
- Anchor: `ProfileFieldChangeRepository.HistoryByUserField` / `UserRepository.DeleteAccount`
- Evidence: `backend/infrastructure/repository/profile_field_change/profile_field_change_repository.go:29-32`, `:59-79`; `backend/infrastructure/repository/user/account_deletion.go:144-166`; `backend/infrastructure/migration/sql/0001_tables.sql:443-445`; `backend/webapi/controller/user_profile/user_profile_controller.go:110-133`; `backend/webapi/router/user_profile/user_profile_routes.go:17`
- Cost: Someone opens "about this account", which fills `pfc:history:username:&lt;uid&gt;` for 720 h. The account is then deleted and its rows cascade away, but nothing drops the key. `GET /api/profile/&lt;id&gt;/username-history` needs no sign-in and never checks that the account exists. It keeps returning the old usernames until the TTL ends. In the 30-day waiting period the same route also answers from the database, although the account must look deleted.
- Fix: In `UsernameHistory`, call `userRepo.FindByID` first and answer "user not found". Delete `pfc:user:&lt;uid&gt;` and `pfc:history:*:&lt;uid&gt;` after `DeleteAccount` commits. A TTL of minutes is enough.
- Guard: Extend `TestLeavingHidesThePersonEverywhere` with this route, plus a case that warms the cache before deletion.

### C-02 — A failed database read is cached as "does not follow" for five minutes

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `C9:backend/infrastructure/repository/follow/follow_repository.go:followRepository.Exists`
- Probe: C9, C2
- Anchor: `followRepository.Exists`
- Evidence: `backend/infrastructure/repository/follow/follow_repository.go:182-196`; readers `backend/application/usecase/thread/thread_service_privacy.go:31-37`, `backend/application/usecase/thread/thread_service_command.go:81-87`, `:395-414`, `backend/application/usecase/user_profile/user_profile_service.go:331`; same pattern `backend/infrastructure/repository/faculty/faculty_repository.go:63-73`
- Cost: The query error is dropped, `false` is cached, and `nil` is returned. After one statement timeout, a real follower gets "this account is private" or "not allowed to reply" for five minutes after the database recovers. In the faculty list, a failed count followed by a good page caches `Total: 0` for 24 h. It fails closed, so nothing leaks.
- Fix: Check `.Error` and return before `Set`, as `IsBlocked` and `IsMuted` already do. Do the same for the faculty count.
- Guard: A repository test with a cancelled or closed read connection that asserts an error and no key.
- **Also seen by:** reliability.

### C-03 — Group chat changes report failure after they were saved when Redis is down

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `C12:backend/infrastructure/repository/chat_room/chat_room_repository.go:ChatRoomRepository.DeleteGroup`
- Probe: C12; rule "The app must keep working when Redis is down" (`backend/CLAUDE.md:73`)
- Anchor: `ChatRoomRepository.DeleteGroup`, `UpdateGroup`, `UpdateEncryptedKey`
- Evidence: `backend/infrastructure/repository/chat_room/chat_room_repository.go:315`, `:349`, `:361-377`; `backend/application/usecase/chat_room/chat_room_service.go:279-294`; `backend/webapi/controller/chat_room/chat_room_controller.go:225-228`, `:134-137`; `backend/infrastructure/cache/breaker.go:26-31`
- Cost: The owner deletes a group during a Redis outage. The row is gone, then the error of `cache.Delete` is returned. The media loop is skipped, so private chat files stay in the bucket with no row pointing at them. `room:removed` is not sent and the owner sees an error. A retry fails, because the group no longer exists. Editing a group shows a false error in the same way.
- Fix: Ignore the cache error after the commit (`_ = r.cache.Delete(...)`), as `AddMembersBulk` and `RemoveMember` do.
- Guard: A repository test for the three methods with an unreachable Redis client.
- **Also seen by:** reliability.

### C-04 — Correcting a faculty by hand, as the going-live guide says, shows the old one for a day

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `C2:docs/going_live.md:docs/GOING_LIVE.md`
- Probe: C2
- Anchor: `docs/GOING_LIVE.md` section 5; keys `userfaculty:user:&lt;uid&gt;`, `user:meta:&lt;uid&gt;`
- Evidence: `docs/GOING_LIVE.md:69`; `backend/infrastructure/repository/user_faculty/user_faculty_repository.go:50`, `:92`; `backend/webapi/utils/feed_builder.go:210`, `:290`; `backend/infrastructure/cache/cache.go:18`; `backend/webapi/router/admin/admin_routes.go:35`
- Cost: The operator answers a legal correction request with an SQL update. The app keeps showing the old faculty on posts and lists for up to 24 h, and the guide does not say so.
- Fix: Add "then press Clear cache in the admin" to that row. That button keeps sessions, limits and emails.
- Guard: None needed beyond the line in the guide.

### C-05 — The live Redis settings are not in the going-live guide

- **Severity:** medium · **Effort:** S · **Confidence:** plausible · **Kind:** debt · **Status:** new
- **Fingerprint:** `C6:docs/going_live.md:docs/GOING_LIVE.md`
- Probe: C6
- Anchor: `docs/GOING_LIVE.md` section 1
- Evidence: `docs/GOING_LIVE.md:3`, `:7-19`; `docker-compose.yml:24-25`; `backend/infrastructure/cache/cache.go:36-38`; `backend/application/usecase/auth/auth_service.go:385-387`; `backend/application/usecase/email/email_service.go:49`
- Cost: Sessions and the email queue share Redis with the page cache. Only the compose command sets `volatile-ttl`, and the guide lists neither `REDIS_ADDR` nor a policy. On a managed Redis with a no-eviction policy, a full memory makes `openSession` fail, so nobody can sign in. With an all-keys policy, sessions and queued emails can be evicted.
- Fix: Add a Redis row: address, password, `volatile-ttl`, memory size and persistence.
- Guard: At start, read `maxmemory-policy` and log a warning when it is not a `volatile-*` policy.
- Settle: Which Redis the live site will use, and its policy.
- **Also seen by:** infrastructure.

### C-06 — A reader can put an old value back right after a write removed it, for up to 24 hours

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `C3:backend/infrastructure/repository/thread_media/thread_media_repository.go:cache-aside fills in `ThreadMediaRepository`, `userFacultyRe`
- Probe: C3
- Anchor: cache-aside fills in `ThreadMediaRepository`, `userFacultyRepository`, `followRepository`, `userBlockRepository`, `ChatRoomRepository`
- Evidence: `backend/infrastructure/repository/thread_media/thread_media_repository.go:19`, `:39-45`, `:97-116`; `backend/webapi/controller/thread/thread_controller.go:81-91`; `backend/infrastructure/repository/user_faculty/user_faculty_repository.go:47-50`, `:106-107`; `backend/webapi/utils/feed_builder.go:186-206`, `:290`; `backend/infrastructure/repository/follow/follow_repository.go:223-236`; `backend/infrastructure/repository/user_block/user_block_repository.go:78-86`; `backend/infrastructure/repository/chat_room/chat_room_repository.go:259-267`
- Cost: A fill reads the database, a writer commits and deletes the key, then the fill stores what it read. The window is milliseconds, but the result lasts the full TTL.
  - Photos: a post is visible before its photos are saved. A feed read that overlaps `SaveAll` caches "no photos", and everyone sees the post without them for 24 h.
  - Permissions: an unfollow, a block or a removal from a group can be undone in the cache for five minutes.
- Fix: Save the post with its photos and poll in one transaction, so the empty state is never visible. For permission keys and 24 h keys, write a short tombstone on invalidation and fill with set-if-absent.
- Guard: A repository test that interleaves read, write plus delete, and fill, and asserts the new value.

### C-07 — A campus change in the seeder stays invisible for up to 30 days

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `C10:backend/infrastructure/cache/cache.go:facultyLocationRepository.InvalidateFacultyLocations`
- Probe: C10
- Anchor: `facultyLocationRepository.InvalidateFacultyLocations`
- Evidence: `backend/infrastructure/cache/cache.go:20-23`; `backend/infrastructure/repository/faculty_location/faculty_location_repository.go:53-55`, `:82-89`; `backend/infrastructure/seeder/faculty_location_seeder.go:32-47`; `backend/infrastructure/migration/migrate.go:125`
- Cost: The seeder is the only writer and runs at migration. It never drops the two list keys, and `InvalidateFacultyLocations` has no caller. A new campus or address is deployed, but signup, profile and event forms show the old list for up to 720 h.
- Fix: Use `DefaultTTL` for this small list and delete the unused method and constant.
- Guard: None needed with a short TTL.

### C-08 — Deleting an event or a community clears its cached posts on the wrong side of the delete

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `C3:backend/infrastructure/repository/event/event_repository.go:eventRepository.Delete`
- Probe: C3
- Anchor: `eventRepository.Delete`, `communityRepository.Delete`, `communityMemberRepository.SaveWithTx`
- Evidence: `backend/infrastructure/repository/event/event_repository.go:186-190`; `backend/infrastructure/repository/community/community_repository.go:84-100`; `backend/infrastructure/repository/_shared/post_cache.go:32-41`; `backend/infrastructure/repository/community_member/community_member_repository.go:56-65`; `backend/application/usecase/community/community_service.go:109-130`
- Cost:
  - Event: the posts are dropped before the delete, so a reader can cache the deleted event's name again for five minutes.
  - Community: the search for its posts runs after they are gone, so it finds none. `FindByID` still returns those posts for five minutes.
  - New community: the creator's list is dropped inside the open transaction. A refill before the commit hides the new community for a minute.
- Fix: Read the ids first, delete, then call `ForgetPosts(ids...)`. In `CommunityService.Create`, forget after `Transaction` returns.
- Guard: Tests that warm the entries, delete, and assert that the keys are gone.

### C-09 — The cache records do not match the keys in the code

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** drift · **Status:** new
- **Fingerprint:** `C1:backend/claude.md:backend/CLAUDE.md`
- Probe: C1, C11
- Anchor: `backend/CLAUDE.md` cache sections; `user:&lt;uid&gt;:avatar`, `user:meta:&lt;uid&gt;`
- Evidence: `backend/CLAUDE.md:83`, `:89`, `:94`; `backend/infrastructure/cache/cache.go:491-495`; `backend/infrastructure/repository/faculty/faculty_repository.go:69-71`; `backend/webapi/utils/feed_builder.go:26`, `:47-49`, `:212-222`; `backend/application/usecase/user_profile/user_profile_service.go:32-34`, `:299-304`; `backend/infrastructure/repository/user/user_repository.go:250-254`
- Cost: About 35 key families have no list. The avatar key and the faculty key are each built in two packages, held together only by a comment or by nothing. If one copy changes, photos stay old for an hour and faculties for a day, with no error.
- Fix: Correct the three lines, add a short table of families (key, owner, TTL, what drops it), and move the two shared builders to one package.
- Guard: A test that both builders return the same string, until there is only one.

## Noted, lower value

- C2: after a rename, followers and following lists show the old name for up to 5 minutes; `UpdateInfo` does not drop them. `backend/infrastructure/repository/user/user_repository.go:187-195`, `backend/infrastructure/repository/follow/follow_repository.go:461-465`
- C4: shared For You sources with fewer than 20 posts are never cached, so a quiet faculty is read for each student. Single-flight covers only simultaneous requests. `backend/infrastructure/repository/thread/for_you.go:152-154`, `backend/infrastructure/repository/thread/thread_list.go:22-23`
- C4: trending scores have no single-flight, unlike topics and top lists; the pages are hidden. `backend/infrastructure/repository/trending_user/trending_user_repository.go:239-266`, `backend/infrastructure/repository/trending_thread/trending_thread_repository.go:241-260`
- C2: Block from a post does not refresh `['chat']`, `['profile','me']` or `['blocked-users']`; Block from a profile does. `frontend/hooks/usePostModeration.ts:37-39`, `frontend/hooks/useAccountAction.ts:36-49`
- C2: an accepted follow request drops `['threads', id]` but not `['user-media', id]` or the people lists. `frontend/hooks/useLiveEvents.ts:183-187`
- C11: cached users include the email address, although `preloadPost` keeps it out of cached posts on purpose. `backend/domain/model/user/user.go:63`, `backend/infrastructure/repository/follow/follow_repository.go:461-462`
- C8: `ViewerFlags` is uncached by choice, but `GetFollowingSet` loads everyone a person follows to check a few ids, thousands for some. `backend/infrastructure/repository/follow/follow_repository.go:223-237`
- C10: `user:following:&lt;uid&gt;` is deleted but never set. `backend/infrastructure/repository/follow/follow_repository.go:54-56`, `:113`, `:148`
- Dead code: `ZAddReplace`, `ZRevRangeWithScores` and `SIsMember` have no caller found. `backend/infrastructure/cache/cache.go:317`, `:377`, `:398`; unused helper `backend/infrastructure/repository/thread_poll/thread_poll_repository.go:335-343`
- For Database, plausible: GOING_LIVE tells the operator to remove a gender. A NULL reads as `""`, and the next profile save writes `""`, which the CHECK refuses. `docs/GOING_LIVE.md:69`, `backend/infrastructure/migration/sql/0001_tables.sql:628`, `backend/infrastructure/repository/user_profile/user_profile_repository.go:36-42`

## Probed and clean

- C2, key families and what drops them:

| Family | TTL | Dropped by | Result |
|---|---|---|---|
| `thread:id` | 5 min | `ForgetPosts` on edit, reply permission, archive, like, save, repost, reply, share, poll | clean, except the delete finding |
| `thread:media`, `poll:thread` | 24 h, 1 h | their own save, delete and vote | race only |
| `poll:&lt;id&gt;:user:&lt;uid&gt;` | 5 min | overwritten on vote, tag on delete | clean |
| `thread:top`, `feed:shared`, `feed:new`, `feed:foryou` | 1 min, 15 s, 15 s, 30 min | TTL is the contract; visibility is checked per viewer on each page | clean |
| `topics` | 5 min | TTL is the contract | clean |
| `user:id` | 5 min | info, password, onboarding, start and undo of deletion | clean |
| `profile:user`, `user:&lt;uid&gt;:avatar` | 5 min, 1 h | every profile save | write-back finding |
| `userfaculty:user`, `user:meta` | 24 h | faculty save, delete and rename | hand edits only |
| `user:privacy` | 5 min | `UpdateUserSetting` | clean |
| `user:stat`, `follow:exists`, `user:following:set`, `follows:user`, `follow:mutual`, `trending:mutual-search` | 5 min, mutual 1 h | follow, unfollow, accept, and block through unfollow | error caching and race |
| `block:exists`, `mute:exists` | 5 min | block, mute and their undo | race only |
| `user:exists:*` | 30 s, only when true | register | clean |
| `user:onboarding` | 30 days, only when true | never changes back | clean |
| `pfc:*` | 5 min, 30 days | `Record` | deletion finding |
| `chat:room`, `chat:member` | 5 min | add, remove, edit, delete | error finding |
| `community:id:v2` | 5 min | edit, delete, members, category rename | clean |
| `category:*`, `faculty:*` | 24 h | every admin change | clean, except the count |
| `faculty_locations:list` | 30 days | nothing | finding |
| `event:thread_pin` | 5 min | pin and unpin | clean |
| `explore:*` | 1 min | per person on follow, block, mute, join, request, pin, profile | clean |
| `trending:*` | 5 min to 24 h | weekly snapshot tag for history; TTL for scores | clean |

- Cross-user data — keys with viewer data carry the viewer id (`explore:*`, `feed:foryou`, `feed:new`, votes). `thread:top` adds the viewer for following, communities, liked and saved, and `pageOfIDs` checks visibility again. Follow lists are filtered for blocks after the cache.
- Frontend sign-out — `queryClient.clear()` runs on logout, login, signup and an ended session; drafts, search history and columns are stored per user.
- C5 — missing polls, media, votes and pins are cached and dropped on creation. Username and email misses are left uncached on purpose, with the reason written in the code.
- C7 — no in-process data tier in the backend; single-flight groups hold nothing after the call.
- C11 — no tenant data without its owner in the key; one application uses this Redis, so the missing prefix has no cost today.
- C12, the rest — timeouts of 1 s, a breaker, session checks that continue when Redis is down, limits that fail open, and hit counters in the minute log.
- Rules — no inline `tag:` strings outside `tag_keys.go`; tagged values live at most 24 h against a 48 h tag; every cached page has a TTL; the admin button uses `ClearExcept` with prefixes that match the session, limit, refresh and email keys.

## Not applicable

- C7, replicas of a local tier and service worker — neither exists.
