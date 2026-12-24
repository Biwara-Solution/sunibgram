# CLAUDE.md — Backend

Guidance for Claude Code when working in this directory.

## Architecture

Strict Clean Architecture, feature-modular. Every layer (`domain/`, `application/`, `infrastructure/`, `webapi/`) is split into per-module subdirectories so each feature is locatable as a folder. **Dependency rule: `CMD → WebAPI → Application → Domain ← Infrastructure`**. Domain has zero external imports.

### Layer / module map

| Layer | Path | Package convention | Responsibility |
|---|---|---|---|
| Domain (model) | `domain/model/<m>/` | `<m>model` (e.g. `threadmodel`, `usermodel`) | Structs, GORM tags, business logic, validation |
| Domain (repo iface) | `domain/repository/<m>/` | `<m>repoiface` | `IXxxRepository` interfaces |
| Domain (svc iface) | `domain/service/<m>/` | `<m>svciface` | `IXxxService` interfaces |
| Application (usecase) | `application/usecase/<m>/` | `<m>uc` | Implements `IXxxService`; orchestration only |
| Application (helper) | `application/helper/` | `helper` | Cross-cutting: pagination, hashtag extraction, media upload, chat crypto, notification helper |
| Infrastructure (repo impl) | `infrastructure/repository/<m>/` | `<m>repo` | Implements `IXxxRepository`; GORM + Redis |
| Infrastructure (shared) | `infrastructure/repository/_shared/` | `infrarepoShared` | `tag_keys.go`, `post_cache.go`, `interaction_query.go` (`InteractionRepo`), `cursor.go`, `people_columns.go`, `leaving.go`, `name_errors.go`, `explore_cache_invalidation.go` |
| Infrastructure (others) | `infrastructure/{cache,storage,socket,scheduler,email,ratelimit,config,migration,seeder}/` | one package per subdir | Cross-cutting infra |
| WebAPI (controller) | `webapi/controller/<m>/` | `<m>ctrl` | Fiber handlers → parse request → call service → DTO |
| WebAPI (controller shared) | `webapi/controller/_shared/` | `ctrlshared` | `RequireAuth`, `ParseIDParam`, `ParseCursor`, `HandleServiceError`, `FormText` (text from a form, with one kind of line break), `Posts` (the only builder of post responses) |
| WebAPI (router) | `webapi/router/<m>/` | `<m>route` | Per-module `Register<Xxx>Routes(...)` |
| WebAPI (router entry) | `webapi/router/router.go` | `router` | Top-level `Register(...)` that calls every per-module register |
| WebAPI (dto) | `webapi/dto/<m>/` | `<m>dto` | Request/response structs; WebAPI only |
| WebAPI (dto shared) | `webapi/dto/_shared/` | `utils` (dir/pkg name intentionally mismatched) | `FormattedTime`, `Wrap` — JSON time helpers |
| WebAPI (utils/middleware/socket) | `webapi/{utils,middleware,socket}/` | per dir | Claims, FeedBuilder, JWT and upload middleware, live connection, timeago |
| CMD | `cmd/main.go`, `cmd/bootstrap/` | `main`, `bootstrap` | Start and wiring: `repositories.go`, `services.go`, `controllers.go`, `server.go`, `database.go` |

**Go module:** `github.com/sunibgram`

### Cycle merges (matching tightly-coupled features in one package)

Some domain entities share bidirectional GORM relations and must therefore live in the same package. These pairs are intentionally merged:

| Merged into | Why |
|---|---|
| `user_faculty` → `user/` (both `usermodel`) | `User.UserFaculty` ↔ `UserFaculty.User` mutual struct field |
| `event` → `thread/` (both `threadmodel`) | `Thread.ThreadEvents` ↔ `ThreadEvent.Thread` mutual struct field |
| `community_member` usecase → `community/` (`communityuc`) | Mutual helper calls between community and community-member services |
| `community_member` + `community_thread` controllers → `community/` (`communityctrl`) | Share `CommunityController` helpers |

---

## Adding a New Feature

One file per concern, one module-dir per feature, **at every layer**.

```
domain/model/xxx/xxx.go                          // package xxxmodel
domain/repository/xxx/i_repository.go            // package xxxrepoiface
domain/service/xxx/i_service.go                  // package xxxsvciface
application/usecase/xxx/xxx_service.go           // package xxxuc
infrastructure/repository/xxx/xxx_repository.go  // package xxxrepo
webapi/dto/xxx/xxx_dto.go                        // package xxxdto
webapi/controller/xxx/xxx_controller.go          // package xxxctrl
webapi/router/xxx/xxx_routes.go                  // package xxxroute
```

Wire in:
1. `infrastructure/migration/sql/NNNN_name.sql` → a new numbered file with the table, its links and indexes. Never edit a file that has already run. Models carry no index tags: the SQL is the truth
2. `cmd/bootstrap/` → `repositories.go` (`xxxrepo.New...`) → `services.go` (`xxxuc.New...`) → `controllers.go` (`xxxctrl.New...`)
3. `webapi/router/router.go` → import `xxxroute "github.com/sunibgram/webapi/router/xxx"` + call `xxxroute.RegisterXxxRoutes(api, xxxCtrl, ...)`

If the new entity's GORM relations create an import cycle with another entity (mutual struct fields), merge their `<m>model` files into a single directory rather than fight the cycle.

---

## Key Patterns

**R/W DB split** — repos take `writeDB, readDB *gorm.DB`. Mutations → `writeDB`, queries → `readDB`. Both are the same Postgres today. The split keeps slow reads from taking the connections that writes need, so keep it, but do not expect a second server.

**Redis cache** — `cache.Get → readDB → cache.Set`. Invalidate on mutations. Keys: `entity:id`, `entity:list:page:limit`. The app must keep working when Redis is down, so never depend on a cached value.

**Cache invalidation tiers** — pick the right one for the access pattern:

| Tier | When | API |
|---|---|---|
| Direct delete | Key is deterministic (one cached value per `entity:id`) | `cache.Forget(ctx, key1, key2...)` |
| Reverse-index tag | Many parametric keys share an entity (pagination, query variants) | `cache.RegisterCacheKey(ctx, tag, key)` on Set + `cache.InvalidateTag(ctx, tag)` on mutation |
| Pattern SCAN (batched) | Global low-cardinality families with no registry, or legacy paths | `cache.DeleteByPatterns(ctx, patterns...)` |

Prefer tags over SCAN. Tags are O(set size), SCAN is O(keyspace). All tag builders live in `infrastructure/repository/_shared/tag_keys.go` (package `infrarepoShared`) — never inline `"tag:..."` strings. Tag set TTL = 48h (`cache.TagTTL`); any cached value with longer TTL must register under a different mechanism. A set drops the keys that already ended.

**Fill, not Set** — a copy of the database is written with `cache.Fill` or `FillMany` and dropped with `Forget` or `InvalidateTag`. `Forget` leaves a mark for five seconds, so a read that began before the change cannot put the old value back. `Set` and `Delete` are for what exists only in Redis. Names of entries that several packages use are in `domain/repository/cache`.

**What is cached** — the main families. The rest is next to its repository.

| Keys | Lives | Owner |
|---|---|---|
| `thread:id:<id>`, `thread:media:<id>:list` | 5 minutes, 24 hours | `repository/thread`, `thread_media` |
| `feed:foryou:<uid>:<visit>` | 30 minutes | `repository/thread/for_you.go` |
| `user:id:<uid>`, `profile:user:<uid>`, `user:<uid>:avatar`, `user:meta:<uid>`, `userfaculty:user:<uid>` | 5 minutes to 24 hours | names in `domain/repository/cache` |
| `user:following:*`, `user:stat:<uid>` | 5 minutes | `repository/follow` |
| `chat:room:<id>`, `chat:member:<room>:<uid>` | 5 minutes | `repository/chat_room` |
| `faculty:*`, categories | 24 hours | `repository/faculty`, `category` |
| `explore:*` | 1 minute | `repository/explore` |
| `session:*`, `ratelimit:*`, `once:*`, `email:*` | their own time, exist only in Redis (sessions are also in the database) | `repository/session`, `ratelimit`, `middleware`, `usecase/email` |

**Tag invariant** — every Set of a key that should be tag-invalidatable must register under the tag. Half-migration = permanent stale (until cache TTL). Migrate one entity surface at a time: change all Set sites first, then switch invalidate path.

**Posts in the cache** — `thread:id:<id>` (`infrarepoShared.PostKey`) is the only entry that holds a post. Lists hold ids or are not cached at all, so any change to a post deletes that one key with `ForgetPosts`, and every list shows the new version. A cached post never holds the post it reposts. What the viewer did (liked, saved, reposted, pinned) is never cached: `ViewerFlags` reads it for a whole page in one query.

**Names inside cached posts** — `FeedBuilder.AuthorField` in `webapi/utils/feed_builder.go` overlays avatar and faculty from `user:meta:<uid>`. Names have no overlay, so these changes call `ForgetRecentPosts` (the newest 500 matching posts; older ones correct themselves when the entry expires):

| Mutation | Required invalidation |
|---|---|
| User, community or event is renamed or removed | `ForgetRecentPosts` for its posts, plus its own keys |
| `UserFaculty.Save/Delete` | `userfaculty:user:<uid>`, `user:meta:<uid>`, `user:id:<uid>`, `profile:user:<uid>` |
| `Faculty.Update/Delete` | `faculty:id:<id>`, `faculty:list:*`, `profile:user:*`, `userfaculty:user:*`, `user:meta:*`, `explore:*` |

**File validation** — lives in `domain/model/<m>/`. `mediamodel.ValidateImageExt` (jpg/jpeg/png/webp) in `media/media.go`. `threadmediamodel.ValidateThreadMediaExt` in `thread_media/thread_media.go`. Never in application layer.

**File upload** — endpoints accepting files use `ctx.FormValue` + `ctx.FormFile` (multipart). No-file endpoints use `ctx.BodyParser` (JSON).

**Storage** — two buckets, `media` (public) and `private` (signed links only), on Tencent COS. The table is under "Storage Buckets". Only `infrastructure/storage/cos_client.go` knows about buckets: it reads the bucket from the start of the key (`chat/*` and `document-event/*` are private). The storage interface takes only `objectName` (`"avatar/<uuid>.jpg"`).
- COS speaks the S3 protocol, so the Go library for S3 is used, without the checksums it adds: Tencent refuses those.
- The server does not start when one of the six `COS_*` settings is missing.
- `GetURL` gives `<COS_CDN_BASE_URL>/<object>`, `GeneratePresignedURL` a link that ends.

**Smaller photos** — `application/usecase/storage/small_copies.go` stores narrower JPEG copies next to a photo when it is uploaded. The name says which exist (`post/<uuid>-w320-640.jpg`), so no column is needed. Deleting a photo deletes its copies. The frontend picks one with `lib/photo.ts`. Chat photos have none.

**Auth** — JWT middleware at `webapi/middleware/auth_middleware.go`. Claims: `utils.Get(ctx)` from `webapi/utils/ctrl_helpers.go` → `Claims{UserID, Username, Email, RoleID, RoleName, SID}`.

**Closed accounts** — an admin closes an account with a reason (`POST /api/admin/users/:id/close`, `/reopen`). It sets `closed_at` and a `delete_after` far away, so everything that hides a leaving person hides this one too. They get the reason by email and cannot log in, register again or reopen it. The job never deletes them.

**New posts** — every post, reply, quote and community post goes through `ThreadService.Create` with a `NewPost`, and both controllers call `threadctrl.CreatePost`. Put a new rule there.

**Errors** — the app looks up an error by its exact sentence in `frontend/lib/errorText.ts`. When you change one, change it there too: a test checks that each sentence still exists.

**Deleted accounts** — `DELETE /api/auth/account` with the password sets `users.delete_after` to 30 days later and signs the person out everywhere. A login before that day clears it. `scheduler.DeletedAccounts` then deletes the files, and after them the account.
- Until then the account looks deleted to everyone. Every query that shows people, or something they made, needs `infrarepoShared.NotLeaving(column)`, or `delete_after IS NULL` where `users` is joined already. `ApplyThreadVisibility`, `ApplyBlockFilterOnColumn`, `FindByID`, `FindByIDs` and `FindByUserName` have it. `TestLeavingHidesThePersonEverywhere` goes through the lists: add a new one there.
- An empty name in a chat, an event or a notice means a deleted account. The app shows "Deleted account".
- At once: a community without another admin gets its longest member as admin, and open events that people joined are cancelled.
- A new table with something counted needs a line in `deleteAccountSQL`, and a new file column one in `StoredFiles` (`infrastructure/repository/user/account_deletion.go`).

**Lists of posts** — always `threadRepo.List` with a `threadmodel.ListFilter`; never write a new query for a list of posts. It applies the privacy rules (`ApplyThreadVisibility` in `infrastructure/repository/thread/thread_visibility.go`: blocks, mutes, private accounts, closed communities, and the same for the post a repost points at). Controllers read `ctrlshared.ParseCursor` and answer with `Posts.SendPage` or `Posts.SendMediaPage`. The response has `meta.next_cursor`; it is missing on the last page. There is no total.
- Recent lists continue after the last post seen, so new posts never shift or repeat rows.
- Test a slow list with a common search word and with someone who follows thousands: those are the cases where Postgres picks a bad plan. Postgres reuses its plan of a query, so also try the slow list more than five times on one connection. Only queries with `ILIKE` or `~*` are planned again each time (`searchPool` in `infrastructure/config/db.go`).
- Top lists rank the newest 1,000 matches. An order of 20 or more posts is shared for a minute.
- What `List` hides for everybody (archived, ended after 24 hours, banned from the community) is SQL beside the privacy rules. A new reason to hide a post goes there, and in `WhyHidden`, which gives the page its words.
- A quote is a post with `original_thread_id` (`IsQuote`); a repost has no text of its own. `Shown` gives the post that people see.
- A profile has one pinned post.

**24-hour posts** — `Thread.IsDayPost()`. Only the author sees who reacted, replies go to the author as a message, and after the end only the archive shows it.

**Archive** — `archived_at` and `archive_rule` (`author`, `age`, `day`, `never`). Only whole posts are archived, and their replies and reposts hide with them. A restored post gets `never`, so the automatic archive leaves it alone.

**Own feeds** — topics and people in any order, private or public, up to 20 for each person. A topic is found as a whole word (`aroundWord`). Keep its list of separators short and ASCII: a pattern like `\W` makes Postgres ignore the text index.

**Insights** — a view is one person who saw one post, counted by where they saw it. Every new list of posts in the frontend needs `seenIn`, or its views land in "Other places".

**Search** — `/api/explore/top|latest|people|communities` and `/api/events?q=`. Posts take the filters `faculty`, `days` and `from`. People, communities and events page with `ctrlshared.ParsePageCursor` and `ctrlshared.NextPage`; use these two for any new list that has no natural cursor.

**Topics** — `GET /api/hashtags/topics` counts the hashtags of public posts when it is asked, and keeps the answer for five minutes. There are no counters to update. Only a tag used by two or more people shows.

**Other lists** — services return `([]T, int64, error)`. Controllers wrap in `<m>dto.PaginatedXxxResponse{Data, Meta: threaddto.FeedMeta{Total, Page, Limit}}`.

**For You** — `infrastructure/repository/thread/for_you.go` gathers a small pool of posts (own new posts, people you follow, your communities, liked by people you follow, your faculty, popular, new) and reads what the student did in the last 12 weeks. `for_you_rank.go` guesses what they will do with each post and orders the pool. Every number that shapes the feed is in that file, and `TestScoresMatchTheApprovedExample` holds the approved result. The order is made once per visit and kept for 30 minutes under `feed:foryou:<uid>:<visit>`; the cursor carries the visit. After the ranked posts the feed goes on with everything older, newest first, and ends with posts already seen three times. The popular, newest and faculty posts are the same for many students, so `sharedPosts` reads them once every 15 seconds. They hold ids only, and who may see a post is checked for each student afterwards. Keep a new source shared when it does not depend on the student: 1,000 people who open the app together are what the database notices first. If ranking fails the feed is newest first, never empty. `feed_score` is raw weighted engagement, written every minute by a job in `infrastructure/scheduler/jobs.go`; the ranking applies the age. Private messages are never used, and no AI model.

**Feed records** — `feed_signals.go`: `post_seen` (deleted after 30 days, see the Privacy page), `post_hidden` (Not interested; undo deletes the row) and `threads.view_count` (different people who saw it; not in the model, so saving a post can never overwrite it).

`GET /threads/feed/new-count?since_id=<id>` counts posts after `meta.last_id` of the first For You page, up to 100.

**Chat** — each member has one `last_read_chat_id`; unread counts and the read mark (`read_up_to`, the lowest position in the room) come from it. A private room is unique by `pair_key`, so create it with `SavePrivate`. `last_read_at` holds when they read, for "Read 14:30".
- The person who is in a group the longest manages it (`ownerSQL`): only they delete it or remove people. When they leave, the next one takes over. A group holds up to 100 people.
- Nobody can add a person who blocked them, or whom they blocked. A room between two such people opens, but nothing can be sent (`blocked_by`).
- A deleted message stays in the list as an empty row with `deleted_at`, also where it was answered.
- Rooms and messages page by cursor. In the frontend, change cached chats only through `hooks/chat/chatCache.ts`.

**Communities** — one list: `/api/explore/communities`, with `q`, `category` and `membership` (`joined` or `not_joined`), all optional. `GET /communities/:id` also says what the viewer is there (`role`, `is_requested`).
- An admin manages members and those who became an admin later (`CommunityMember.CanManage`, `admin_since`). A community always keeps one admin: `keepAnAdmin` checks it inside the transaction.
- `Remove` lets a person join again, a ban (`community_bans`) does not. `Save` and `Ban` lock the community row, so nobody joins while they are being banned. A banned person sees none of its posts except their own (`notBannedSQL`), and does not find it in search.
- Only members see who is in a private community, but its admins are visible to everyone.
- An admin takes a post out of a community with `DELETE /communities/:id/threads/:threadId`. It stays on the profile of its author. In a private community, and for a reply, it is deleted, because it would become public or have no place.

**Events** — one list: `GET /api/events` with `when` (`upcoming`, `now`, `past`), `show` (`mine`, `joined`), `campus` and `q`, all optional.
- An unofficial event is open at once. An official one needs a document and waits for an admin, also after every change.
- `Find` in the event repository says who may open an event: everyone when it is approved, only the organiser and admins before that. Use it before you answer anything about an event.
- Deleting an event that people joined cancels it: they keep it in their list and get a notice.
- Times are read and written as the campus clock shows them (`eventdto.ParseEventTime`, `EventTime`), and stored with their time zone.
- Notices about an event use `helper.NotifyAboutEvent` and the column `event_id`. The reminder is sent once per start time, a day ahead.

**Codes by email** — `/verification/verify` accepts a code once. Register and forgot password ask for the same code again (`confirmCode`), so knowing only the email is not enough. Register also signs the new account in. Emails are compared in small letters: use `usermodel.NormalizeEmail` on every address that comes in.

**Error handling** — controllers answer every service error with `ctrlshared.HandleServiceError`. "forbidden" is 403, "xxx not found" is 404, "try again in" is 429, the rest is 400.
- An error that wraps another one (`%w`), or names the database or network, is answered as 500 "internal error" and only logged. So never wrap an error that people should read.
- The words people see are in `frontend/lib/errorText.ts`. A new message that they can act on needs a line there.
- A database that does not answer is not "not found": sign-in and refresh check `gorm.ErrRecordNotFound`, because the app signs people out on a 401.

**Mutation responses** — `fiber.Map{"message": "xxx successfully"}`. Creating a post or an event returns it, and register and login return the tokens. GET endpoints return full DTOs.

**Counters** — save or delete the record and change its number in one transaction, and only when a row was really added or removed (`InteractionRepo.Add/Remove`, `addToFollowCounts`, `addToMemberCount`). Then drop the cached copy (`ForgetPosts` for a post).

**Search cache** — search pages are kept per person for a minute. After a follow, block, mute, join or join request call `ForgetExploreOf` for the people involved. `InvalidateExploreCache` clears everyone's pages, so only admin changes and deleted accounts use it.

**Live events** — `hub.Send(userIDs, event, payload)` in `infrastructure/socket/hub.go` reaches people on every server through one Redis channel. Always address people, never rooms: read the members with `MemberIDs`, so someone who left gets nothing. A connection that falls 64 events behind is closed, and the app connects again and loads what it missed. Signing out closes the connection (`EndSessions`). `webapi/socket/socket.go` accepts only typing events from the app. In the frontend there is one connection, opened by `hooks/useLiveEvents.ts`; add new events there.

**Activity** — send a notice with `helper.Notify` (or `NotifyMentioned`) after the change was saved; it runs in the background, and blocks, mutes and "likes off" are applied when it is written. A new kind needs a constant in `domain/model/notification`, a rule in `itemsSQL` (when is this row still true?) and its words in `frontend/components/activity/ActivityRow.tsx`. All likes of a post are one row, and so are its reposts. Rows that were undone (unlike, unfollow, answered request, deleted post) are left out when the list is read, so nothing has to be withdrawn.

**Timed jobs** — add a `Job` in `infrastructure/scheduler/jobs.go` and list it in `StartJobs` (`cmd/bootstrap/database.go`). One server runs it once per period; a run that failed or was missed is done within a minute of the next chance, so a job must be safe to repeat. Never start your own ticker. A counter that many people change at once does not belong in a request: views go to `new_views`, and a job adds them up every minute. Do not put business logic there.

**Running it** — `/health` answers 503 when the database is gone (without Redis the app still works). Once a minute the log shows requests, speed, cache and connections; queries over 300 ms are logged too. On a stop signal the server closes live connections, finishes requests and the emails being sent.

**Lists of people** — answer with `ctrlshared.People` (photo and faculty), or `PeopleWithFollow` when the app shows a Follow button. Following a private account makes a request (`/follows/me/requests`). Blocked and muted people use `ctrlshared.SendMyPeople`.

**Admin** — the lists for admins of the app take `q`, `status` (or `role`) and `page`, and show what waits for an answer first, from the oldest.
- A report keeps the text of the post (`post_text`) and the person it is about (`reported_user_id`, also for a post), so it still makes sense when the post is gone.
- A second report by the same person about the same thing is accepted and not saved while the first one is open.
- `DELETE /api/reports/:id/post` deletes the post, closes every open report about it and tells the author why, without naming the admin.
- A category, faculty, role or report type that is in use cannot be deleted. `infrarepoShared.NameError` turns the database's refusal into "still in use" or "name is already used".
- The roles `user` and `admin` cannot be renamed or deleted, because the code looks them up by name.
- The seeders fill a list only when it is empty, so what an admin renamed or deleted does not come back.
- A new table needs a `COMMENT ON TABLE` in its migration. The Database page shows it, and a test checks it.

**Feedback** — everyone can send it, only admins read it. It has no title and no votes.

**Uploads** — `webapi/middleware/uploads.go` starts a request before its body has arrived, so sign-in is checked first. Limits: 25 MB for files, 1 MB for the rest.

**Redis** — it also holds login limits and the email queue. Sessions are in the table `sessions`, with a copy in Redis for five minutes. Never flush it: use `ClearExcept`, as the admin button does. Give every cached page a time limit, because Redis drops what ends soonest when it is full.

**Application helpers** — reusable logic in `application/helper/`. Use `pagination.go` for limit/offset validation, `hashtag_extractor.go` for parsing. Never put these in domain or webapi.

---

## Storage Buckets

How to make them is in [docs/GOING_LIVE.md](../docs/GOING_LIVE.md). `bucketPrefixMap` in `application/usecase/storage/storage_service.go` decides the prefix. The bucket is never stored in the database.

| Bucket | Env Var | Access |
|---|---|---|
| media | `COS_BUCKET_MEDIA` | Public, at `COS_CDN_BASE_URL` |
| private | `COS_BUCKET_PRIVATE` | Signed links only |

| Upload Type | Key Prefix | Target Bucket |
|---|---|---|
| `avatar` | `avatar/` | media |
| `banner` | `banner/` | media |
| `post` | `post/` | media |
| `poll` | `poll/` | media |
| `community_banner` | `community-banner/` | media |
| `event_banner` | `event-banner/` | media |
| `group_avatar` | `group-avatar/` | media |
| `chat` | `chat/` | private (presigned) |
| `document_event` | `document-event/` | private (presigned) |

---

## Architecture Rules

1. Business logic → Domain model methods, never Application
2. WebAPI imports Domain interfaces only, never Infrastructure
3. Domain imports standard lib only — zero external packages
4. Application knows Domain interfaces only, never concrete Infrastructure structs. Rules 2 and 4 have a few old exceptions (rate limits, sessions, the email client). `TestLayersOnlyUseTheDomain` lists them and refuses new ones. Use cases that store files still take `*storageuc.StorageUsecase`
5. DTOs in `webapi/dto/<m>/` only — never in Domain or Application
6. New feature → its own per-module subdir in EVERY layer above. Never add files directly to a layer's root dir (except `cmd/` and `webapi/router/router.go`)
7. Cross-cutting code goes in `_shared/` subdirs: `infrastructure/repository/_shared/` (`infrarepoShared`), `webapi/controller/_shared/` (`ctrlshared`), `webapi/dto/_shared/` (`utils`)
