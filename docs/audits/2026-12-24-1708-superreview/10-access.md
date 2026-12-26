# Access — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Summary

11 findings after merging doubles: 2 critical, 3 high, 6 medium.

## Findings

### T-01 — Opening a reply shows the hidden post it answers

- **Severity:** critical · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `T2:backend/infrastructure/repository/thread/thread_repository_query.go:threadCached.FindAround`
- **Checked live:** reproduced: a stranger received the private text in `parent_context`.
- Anchor: `threadCached.FindAround` and `threadCached.pageOfRows`, route `GET /api/threads/:id/chain`
- Evidence:
  - `backend/infrastructure/repository/thread/thread_repository_query.go:76-87` checks only the opened row.
  - `backend/infrastructure/repository/thread/thread_list.go:339-375` attaches every parent without a check.
  - `backend/webapi/controller/_shared/posts.go:181-185` and `backend/webapi/utils/feed_builder.go:463-481` send text, author, photos, poll and counts.
  - `backend/application/usecase/thread/thread_service_query.go:145-168`
  - `backend/infrastructure/repository/thread/thread_visibility.go:34-45`: visibility of a post does not look at its parent.
- Cost: Private account A posts. Follower B, who is public, replies. Stranger C, or someone A blocked, opens B's reply and receives A's private text and photos in `parent_context`. Posts by muted people and by accounts being deleted leak the same way. Lists hide such replies, so only this path leaks.
- Fix: In `FindAround`, set the parent to nil when it is not in the visible set. Keep the reply, as the comment intends. Return "post not available" in its place.
- Guard: Extend `TestReplyIsHiddenWithThePostItAnswers` with `FindAround` for a private, a blocked and a leaving parent author. Today `FindAround` is tested only for a private community post (`thread_visibility_test.go:118-123`).

### T-02 — Every student profile can be read without signing in, which also defeats a block

- **Severity:** critical · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `T3:backend/application/usecase/user_profile/user_profile_service.go:RegisterProfileRoutes`
- **Checked live:** reproduced: 200 without a token.
- Anchor: `RegisterProfileRoutes`, `GET /api/profile/:id` and `GET /api/profile/:id/username-history`
- Evidence:
  - `backend/webapi/router/user_profile/*.go:16-17` uses `OptionalAuth` with no limiter.
  - `backend/application/usecase/user_profile/user_profile_service.go:330-349`: the block check runs only with a viewer.
  - `backend/webapi/controller/user_profile/user_profile_controller.go:98-108`, `112-133`, `318-344`
  - `backend/webapi/middleware/auth_middleware.go:94-102`: a Redis error also turns the viewer into a guest.
  - `frontend/lib/services/profile.ts:137-138` always sends a token.
- Cost: Ids are sequential. A script with no account can collect the name, username, photo, bio, faculty and campus of about 10,000 students, private accounts included. A blocked person drops the `Authorization` header and sees the profile that line 346 says must look nonexistent. Username history checks neither blocks nor accounts being deleted.
- Fix: Use `auth` on both routes. Run the same block and leaving check before returning username history. `OptionalAuth` then has no user and can go.
- Guard: A route test that both paths answer 401 without a token, plus a test that a blocked viewer gets 404 on the history.
- **Also seen by:** records and drift.

### T-03 — A blocked or removed person can still send text into a chat by editing an old message

- **Severity:** high · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `T2:backend/application/usecase/chat/chat_service.go:ChatService.UpdateMessage`
- **Checked live:** reproduced for a blocked person and for someone removed from a group.
- Anchor: `ChatService.UpdateMessage`, route `PATCH /api/chats/messages/:id`
- Evidence:
  - `backend/application/usecase/chat/chat_service.go:202-231` checks only the sender.
  - `backend/application/usecase/chat/chat_service.go:50-56`: `Send` checks membership and blocks.
  - `backend/webapi/controller/chat/chat_controller.go:184-194` sends the new text live to all members.
- Cost: A student blocks a harasser. The harasser edits any old message to 5,000 characters of new text, as often as the write limit allows. It appears live in the victim's chat. Someone removed from a group can do the same.
- Fix: Call `IsMember` and `checkNotBlocked` in `UpdateMessage` after the sender check.
- Guard: A chat service test that `UpdateMessage` fails after a block and after removal.
- **Also seen by:** tests and guards.

### T-04 — Another website can sign a visitor into the attacker's account

- **Severity:** high · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `T5:frontend/app/auth/set-session/route.ts:POST`
- **Checked live:** reproduced on the Next server: a foreign Origin with a text/plain body got a session cookie.
- Anchor: `POST` in `frontend/app/auth/set-session/route.ts` and `frontend/app/auth/clear-session/route.ts`
- Evidence:
  - `frontend/app/auth/set-session/route.ts:16-26` parses any body as JSON. It checks neither origin nor content type, and sets the cookie.
  - `frontend/app/auth/clear-session/route.ts:4-9`
  - `frontend/app/auth/refresh/route.ts:27-29`, `80-87` then trusts that cookie.
- Cost: A malicious page posts a `text/plain` form containing the attacker's own `sid`. The victim's browser stores it and opens Sunibgram as the attacker. Messages, drafts sent and photos posted there belong to the attacker. The other route signs a visitor out.
- Fix: Refuse both requests when `Origin` is not the site's own, and require `application/json`.
- Guard: A route test with a foreign `Origin` and a `text/plain` body that expects 403.
- Settle: In a test browser, submit a cross-site form with `enctype="text/plain"` and check whether the `sid` cookie changes. `SameSite=Lax` should not stop this on a top-level form post.

### T-05 — Uploaded files keep the type that the sender wrote

- **Severity:** high · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `T8:backend/application/usecase/storage/storage_service.go:StorageUsecase.Upload`
- **Checked live:** reproduced: the public address answered `Content-Type: text/html`.
- Anchor: `StorageUsecase.Upload`
- Evidence:
  - `backend/application/usecase/storage/storage_service.go:71-77`
  - `backend/infrastructure/storage/cos_client.go:85-92`
  - `backend/domain/model/media/media.go:48-61`, `70-76` reads only the first 512 bytes.
  - `backend/application/usecase/storage/small_copies.go:57-70`: a damaged photo is stored as it is.
  - `backend/application/usecase/thread_media/thread_media_service.go:166-172` drops the detected type.
- Cost: A student uploads a file that starts like a GIF and continues as HTML, with part type `text/html`. The public photo domain then serves a web page, such as a fake login, on a Sunibgram address.
- Fix: Detect the type inside `Upload` and store that, never the header. Keep the chat rule that turns `video/` into `audio/` for voice notes.
- Guard: Extend `TestSmallCopies` with a part sent as `text/html`, and expect the stored type to be an image type.
- Settle: Upload one such file to a test bucket and read `Content-Type` and `Content-Disposition` at the CDN address.

### T-06 — The live session id is written to the log when Redis fails

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `T6:backend/webapi/middleware/auth_middleware.go:middleware.OptionalAuth`
- Anchor: `middleware.OptionalAuth`
- Evidence:
  - `backend/webapi/middleware/auth_middleware.go:97-100` logs the full `sid` for any cache error, not only a missing session.
  - `backend/application/usecase/auth/auth_service.go:410-455`: the `sid` alone gives a new access token.
- Cost: During a short Redis failure, each profile view writes a working credential to the server log with the user id and IP address. Anyone who can read the log can renew that session once Redis returns.
- Fix: Remove `sid` from the line. If the profile finding is fixed, delete `OptionalAuth` with it.
- Guard: A middleware test that captures the log and finds no `sid` in it.
- **Also seen by:** operability.

### T-07 — Turning a private community public exposes every old post without a warning

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `T2:backend/application/usecase/community/community_service.go:CommunityService.Update`
- Anchor: `CommunityService.Update` and `CommunityForm`
- Evidence:
  - `backend/application/usecase/community/community_service.go:138-141`, `156-158`, `183`: any community admin may switch.
  - `frontend/components/community/CommunityForm.tsx:70-95`, `169-180`: no confirmation, and the choice is titled "Who can join".
  - `backend/infrastructure/repository/thread/thread_visibility.go:37-39`
  - `backend/application/usecase/thread/thread_service_command.go:301-318` deletes a removed private post precisely so that it does not become public.
- Cost: Members wrote for a closed group. One admin changes a setting that talks only about joining, and everyone with an account can read the full history. Nobody is told.
- Fix: Ask for confirmation in the form with a plain sentence. On the server, refuse the change from PRIVATE to PUBLIC unless the request confirms it.
- Guard: A service test that PRIVATE to PUBLIC without the confirmation is refused.

### T-08 — Someone who leaves or is removed from a private community keeps its events

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `T2:backend/infrastructure/repository/community_member/community_member_repository.go:removeMember`
- **Checked live:** reproduced: read, comment and edit all worked after removal.
- Anchor: `removeMember` in `community_member_repository.go`
- Evidence:
  - `backend/infrastructure/repository/community_member/community_member_repository.go:115-141` keeps the invitation. Only `Ban` deletes it, at `:160-168`.
  - `backend/application/usecase/community_event/community_event_service.go:64-70`, `202-233`, `318-328` accepts any invited person.
  - `backend/application/usecase/community_event/community_event_service.go:72-87`: a private community may invite only members.
  - `backend/application/usecase/community_event/community_event_service.go:354-374`: `UpdateComment` has no access check at all.
- Cost: A removed member still reads the place, time, guest list and comments of private events, and can comment. A banned person can still edit old comments there.
- Fix: For a private community, delete the invitations in `removeMember`. Add `canSee` to `UpdateComment`.
- Guard: Extend `TestMembers` with the invitation count after `Delete`, as `TestBan` already does.

### T-09 — The pages of the site send no browser protection headers

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `T11:frontend/next.config.ts:nextConfig`
- Anchor: `nextConfig` in `frontend/next.config.ts`
- Evidence:
  - `frontend/next.config.ts:3-27` has no `headers()`.
  - `backend/cmd/bootstrap/server.go:37-45` protects only API answers.
- Cost: Another site can show Sunibgram in an invisible frame and make a signed-in admin click a button such as "Remove post". Without a content policy, one script injection can read the token and the `sid`.
- Fix: Add `headers()` with `frame-ancestors 'none'`, `nosniff`, a referrer policy and HSTS. Add a full content policy later, because `frontend/app/layout.tsx:21` has an inline script.
- Guard: A test or start check that requests `/login` and reads these headers.

### T-10 — One session id never changes, travels in every token, and outlives a failed sign-out-everywhere

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `T5:backend/application/usecase/auth/auth_service.go:AuthService.RefreshToken`
- Anchor: `AuthService.RefreshToken`, `revokeSessions` and `generateTokenPair`
- Evidence:
  - `backend/application/usecase/auth/auth_service.go:410-455`: the same `sid` is returned, for another 7 days each time, without an end date.
  - `backend/application/usecase/auth/auth_service.go:476-485`: the `sid` is a claim inside the access token.
  - `backend/application/usecase/auth/auth_service.go:271-273`, `317-319`, `323-334`: a Redis error is swallowed and the password change still reports success.
  - `backend/webapi/router/auth/*.go:20`: refresh has no IP limit.
  - `frontend/app/auth/refresh/route.ts:83-87` hands the `sid` to page scripts, which cancels the `httpOnly` cookie.
- Cost: Whoever gets one access token that should last an hour can renew it for as long as the session is kept alive. When a student resets a password after a theft and Redis does not answer, the thief stays signed in and the student is told nothing.
- Fix: Put a hash of the `sid` in the token, stop returning the `sid` to the browser, and add an absolute end date. Return an error from `revokeSessions` and show it.
- Guard: A test that `ForgotPassword` reports failure when the cache does not answer, and a test that a token does not contain the refresh credential.
- **Also seen by:** system design.

### T-11 — Videos keep the place where they were filmed

- **Severity:** medium · **Effort:** M · **Confidence:** plausible · **Kind:** defect · **Status:** new
- **Fingerprint:** `T6:frontend/lib/compressimage.ts:compressImage`
- Anchor: `compressImage` and `StorageUsecase.Upload`
- Evidence:
  - `frontend/lib/compressImage.ts:29` returns a video unchanged.
  - `frontend/lib/compressImage.ts:51-55` removes the place from JPEG photos on purpose, so this is a known risk that was closed only for JPEG.
  - `backend/domain/model/thread_media/thread_media.go:17-31` accepts `.mp4` and `.mov`.
  - `backend/application/usecase/storage/storage_service.go:63-77` stores the original.
- Cost: A student posts a phone video made at home. Anyone who downloads it from the public address can read the coordinates. The Privacy page says "We do not ask for … your location" (`frontend/app/about/(text)/privacy/page.tsx:56`).
- Fix: Remove the metadata from MP4 and MOV files before storing them, and from JPEG on the server too, because the browser step can be skipped.
- Guard: An upload test with a small video that has a location tag, expecting none in the stored bytes.
- Settle: Post one phone video with location enabled, download it and inspect its metadata.
