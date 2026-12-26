# Frontend — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Summary

12 findings after merging doubles: 2 high, 8 medium, 2 low.

## Findings

### F-01 — Saved and Liked cannot be reached between 640 and 999 px

- **Severity:** high · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `F11:frontend/components/layout/sidebar.tsx:Sidebar`
- Anchor: `Sidebar`, `OWN_POSTS`
- Evidence: `frontend/components/layout/Sidebar.tsx:34-39`, `frontend/components/layout/navItems.ts:24-28`, `frontend/app/globals.css:502-505`, `frontend/app/globals.css:524-527`, `frontend/app/globals.css:538-542`, `frontend/components/layout/MainMenu.tsx:67-76`, `frontend/components/layout/PhoneMenu.tsx:25-32`, `frontend/components/feed/FeedLinks.tsx:13`
- Cost: F11. The links carry `side-label`, which is `display: none !important` under 1000 px. The phone drawer that lists them shows only under 640 px. The feed tabs hold own feeds only, and the main menu does not list them. A grep found no other link to `/bookmarks` or `/liked` at this width. A student on an 820 px tablet, or a phone in landscape, saves a post and has no way to open Saved except typing the address. Archive stays reachable through Settings.
- Fix: add Saved and Liked to `MainMenu`, or show them as icon items in the narrow sidebar.
- Guard: a browser test at 390, 820 and 1440 px that every entry of `MAIN_NAV` and `OWN_POSTS` has a visible path.

### F-02 — A post, reply or message can go out without the photo that is still being prepared

- **Severity:** high · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `F10:frontend/components/compose/partfields.tsx:PartFields.addFiles`
- Anchor: `PartFields.addFiles`, `PartFields.addGif`, `MessageField.addFiles`, `canSend`
- Evidence: `frontend/components/compose/PartFields.tsx:46-64`, `frontend/components/compose/parts.ts:58-63`, `frontend/components/compose/Composer.tsx:74-78`, `frontend/components/compose/ReplyBox.tsx:28-30`, `frontend/components/compose/ReplyBox.tsx:53`, `frontend/components/chat/MessageField.tsx:88-99`, `frontend/components/chat/MessageField.tsx:111-121`
- Cost: F10, F17. Preparing is async and only sets a note, and `canSend` does not know about it. A student types text, picks a large photo and presses Post while "Preparing photos" shows. The text goes out alone. In the composer the photo is dropped, because its part no longer exists. In the reply box and in chat it lands in the next, empty draft. A GIF shows no note at all while it downloads.
- Fix: count files in preparation on the part (and in `MessageField`), and block sending while the count is above zero.
- Guard: a component test with a delayed `prepareFiles` that asserts Send stays off.

### F-03 — The composer accepts files up to 25 MB, and the server refuses post files over 5 MB

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `F10:frontend/components/compose/parts.ts:POST_MB`
- Anchor: `POST_MB`, `MaxPostUploadSize`
- Evidence: `frontend/components/compose/parts.ts:5`, `frontend/components/compose/parts.ts:66-75`, `backend/domain/model/media/media.go:18`, `backend/application/usecase/thread_media/thread_media_service.go:140-143`, `frontend/lib/errorText.ts:49`
- Cost: F10. Photos are made smaller first, but videos are not. A student picks a 12 MB phone video and the window shows no problem. The whole file uploads on campus Wi-Fi, and only then the server answers "This file is too big. The limit is 5 MB." Chat (20 MB) and feedback (5 MB) match the server.
- Fix: decide which limit is meant, then use the same number on both sides.
- Guard: a test that reads both constants, or a limits endpoint.

### F-04 — Edit profile shows the wrong campus the first time it opens

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `F9:frontend/components/profile/editprofile.tsx:EditProfile`
- Anchor: `EditProfile`, field `facultyLocationId`
- Evidence: `frontend/components/profile/EditProfile.tsx:31`, `frontend/components/profile/EditProfile.tsx:140-147`, `frontend/node_modules/react-hook-form/dist/index.esm.mjs:2258-2262`, `frontend/node_modules/react-hook-form/dist/index.esm.mjs:1829-1830`, `frontend/components/community/CommunityForm.tsx:138-139`
- Cost: F9, F10. React Hook Form writes the saved value once, when the select mounts. The campus list has not arrived yet, so no option matches. When the options arrive, the browser selects the first one. A student from another campus sees the wrong campus, possibly in a locked field that says it can change again in months. Choosing the campus already shown sends nothing. `CommunityForm` works around this with a `key`. A failed campus load is not shown either.
- Fix: add `key={campuses.length}` to the select, and show a failed load with "Try again".
- Guard: a component test with a delayed campus list.

### F-05 — Failed loads are drawn as "nobody", "0" or an endless skeleton

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `F9:frontend/components/share/sharemodal.tsx:ShareModal`
- Anchor: `ShareModal`, `PeopleFound`, `MentionAutocomplete`, `PostActivity`, `ColumnView`, `FollowingPage`
- Evidence: `frontend/components/share/ShareModal.tsx:17-25`, `frontend/components/share/ShareModal.tsx:109-112`, `frontend/components/chat/ChatList.tsx:68-75`, `frontend/components/thread/MentionAutocomplete.tsx:102-103`, `frontend/components/thread/MentionAutocomplete.tsx:149-150`, `frontend/components/post/PostActivity.tsx:74`, `frontend/components/post/PostActivity.tsx:104-107`, `frontend/components/columns/ColumnView.tsx:50`, `frontend/components/columns/ColumnView.tsx:95-100`, `frontend/app/following/page.tsx:15-16`
- Cost: F9, and DESIGN.md:105 ("An error never looks like an empty feed"). On a bad connection, searching a friend in Send to says "No one with that name", and message search says "Nothing found". Activity shows "Quotes 0". The My faculty column stays grey for good when the profile fails. Following can say "You do not follow anyone yet" to someone who follows many people.
- Fix: read `isError` in these six places and show the failed text with "Try again".
- Guard: a browser test that aborts these requests.

### F-06 — "Is typing" stays on when the other person closes the app

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `F2:frontend/stores/chatstore.ts:chatStore.setTyping`
- Anchor: `chatStore.setTyping`, socket `read`
- Evidence: `frontend/stores/chatStore.ts:19-25`, `frontend/hooks/useLiveEvents.ts:55-60`, `frontend/hooks/useLiveEvents.ts:108-111`, `backend/webapi/socket/socket.go:74-75`, `backend/webapi/socket/socket.go:109-111`, `frontend/components/chat/MessageField.tsx:74`
- Cost: F2. Only the sender's own timer sends `typing:stop`. If the tab closes or the phone loses signal within those 2 seconds, nobody sends it. The server says nothing when a socket ends, and the reader has no timeout. The conversation shows "Typing" in place of the last message until that person writes again or the reader reloads or logs out. A reconnect does not clear it.
- Fix: drop a typing entry after a few seconds in the store, and clear `typingByRoom` in the reconnect callback.
- Guard: a store test with fake timers.
- **Also seen by:** events.

### F-07 — Keyboard focus is lost when the pressed control is replaced

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `F6:frontend/components/profile/profileview.tsx:FollowButton`
- Anchor: `FollowButton` on profiles, `MainMenu` Appearance, `PhotoStage`
- Evidence: `frontend/components/profile/ProfileView.tsx:191-198`, `frontend/components/profile/AuthorCard.tsx:40-46`, `frontend/hooks/useFollowUser.ts:35-37`, `frontend/hooks/useFollowUser.ts:61-64`, `frontend/components/layout/MainMenu.tsx:40-69`, `frontend/components/ui/Menu.tsx:104-109`, `frontend/components/ui/PhotoStage.tsx:26-32`, `frontend/components/ui/PhotoStage.tsx:43-47`
- Cost: F6. Three cases:
  - Follow on a public profile changes `is_following` at once. That changes the `key`, and the button is mounted again without focus.
  - Appearance in the main menu removes the pressed item. Arrows and Escape are handled inside the menu, so they stop working.
  - Next on the last photo removes itself, and the arrow keys stop.
- Fix: keep the follow button mounted and read the state from the profile. Focus the first item when the submenu changes. Hide Next with `aria-disabled` instead of removing it.
- Guard: a browser test that asserts `document.activeElement` after each of the three.

### F-08 — Clearing the birthday says "Profile saved" and changes nothing

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `F10:frontend/components/profile/editprofile.tsx:EditProfile.submit`
- Anchor: `EditProfile.submit`
- Evidence: `frontend/components/profile/EditProfile.tsx:71`, `frontend/components/profile/EditProfile.tsx:77-80`, `backend/webapi/controller/user_profile/user_profile_controller.go:194-199`, `backend/application/usecase/user_profile/user_profile_service.go:254-262`, `frontend/app/about/(text)/privacy/page.tsx:153`
- Cost: F10. An emptied field makes the form dirty but is sent as `undefined`. The server has no way to clear a birthday. A student removes the date, reads "Profile saved", and the date is still stored. The privacy page promises that a birthday is removed when someone takes back their agreement.
- Fix: add a clear flag, as `clearAvatar` has, and send it when the field is emptied.
- Guard: a backend test that clears the date and reads the profile again.

### F-09 — A link opened while logged out is lost after login

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `F11:frontend/components/auth/authguard.tsx:AuthGuard`
- Anchor: `AuthGuard`, `Login`
- Evidence: `frontend/components/auth/AuthGuard.tsx:45-50`, `frontend/components/auth/Login.tsx:46-50`
- Cost: F11. The guard replaces the address with `/login` and keeps nothing. Login always goes to `/`. A student opens an event or post link from a group chat, logs in, and lands on For you. The same happens when a session ends on a deep page.
- Fix: pass the path to `/login` as a parameter and return there, accepting only paths inside the app.
- Guard: a browser test that opens `/events/1` logged out and ends there.

### F-10 — 52 buttons in 42 files turn `disabled` while they save, against the written rule

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `F6:frontend/claude.md:disabled={...isPending}`
- Anchor: `disabled={...isPending}`
- Evidence: `frontend/CLAUDE.md:33`, `frontend/components/ui/Modal.tsx:153`, `frontend/components/settings/BlockedAndMuted.tsx:84`, `frontend/components/community-events/CommunityEventView.tsx:194`, `frontend/components/events/JoinButton.tsx:24`, `frontend/components/auth/Login.tsx:84`, `frontend/app/feeds/[id]/page.tsx:64-65`
- Cost: F6, F15. The rule says such a button loses keyboard focus and to check `isPending` in the handler. A grep finds 52 lines that break it. Only `app/feeds/[id]/page.tsx:65`, `BannedPeople.tsx:46` and `DeleteAccount.tsx:61` follow it. A keyboard user who joins an event, or whose login fails, starts again from the top of the page.
- Fix: one shared button that sets `aria-disabled` and ignores clicks while busy. Start with `Ask` in `Modal.tsx`, which covers every confirmation.
- Guard: an ESLint `no-restricted-syntax` rule on `disabled` with `isPending`.
- **Also seen by:** structure.

### F-11 — A failed theme change or chat mute goes back without saying so

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `F9:frontend/hooks/useusersettings.ts:useUpdateUserTheme`
- Anchor: `useUpdateUserTheme`, `useMuteRoom`
- Evidence: `frontend/hooks/useUserSettings.ts:71-75`, `frontend/components/layout/MainMenu.tsx:59`, `frontend/components/layout/PhoneMenu.tsx:81`, `frontend/components/admin/Frame.tsx:94`, `frontend/hooks/chat/useMuteRoom.ts:17`, `frontend/components/chat/Conversation.tsx:154`, `frontend/app/settings/theme/page.tsx:23-26`
- Cost: F9, F15, and the DESIGN rule that an optimistic action "goes back and says so". A student mutes a busy group on a weak connection, and the group is loud again with no message. Only one of the four theme callers shows an error.
- Fix: put the error toast in the two hooks and drop the copy in the theme page.
- Guard: a hook test that asserts a toast on failure.

### F-12 — Saving a profile downloads every scrolled page of every feed again

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `F4:frontend/hooks/useupdateprofile.ts:useUpdateProfile`
- Anchor: `useUpdateProfile`
- Evidence: `frontend/hooks/useUpdateProfile.ts:18-19`, `frontend/hooks/usePostList.ts:30-33`, `frontend/hooks/usePostList.ts:57-60`, `frontend/node_modules/@tanstack/query-core/build/modern/infiniteQueryBehavior.js:63-72`, `frontend/lib/threadCache.ts:70-72`
- Cost: F4, and DESIGN.md:99 ("no new download"). Any profile save, even a bio change, marks all `['threads']` lists as old. Returning to a feed with 15 loaded pages sends 15 requests one after another. Bookmarks, likes and communities use other keys, so they keep the old photo.
- Complexity: per feed, N loaded pages cost N requests. The fix needs none.
- Fix: patch the reader's own posts with `patchPostsBy`, and only when the photo or username changed.
- Guard: a hook test that counts requests after a save with 3 loaded pages.
- **Also seen by:** caching.

## Noted, lower value

- F4/F15: block or mute from a post does not refresh chat, the blocked list or own counts, while the same action from a profile does. `frontend/hooks/usePostModeration.ts:37-39` against `frontend/hooks/useAccountAction.ts:36-49`
- F10: choosing a community in the composer deletes a written poll without a word. `frontend/components/compose/Composer.tsx:184-188`
- F10: Send to has no limit on people, but the server refuses more than 20. The window then only says "Try again". `frontend/components/share/ShareModal.tsx:55-58`, `backend/application/usecase/share/share_service.go:70`
- F9: the reply panel beside a photo never asks for a second page. `frontend/components/post/PhotoViewer.tsx:34-36`
- F9: About this account leaves out "Earlier usernames" when that request fails. `frontend/app/about-profile/[userId]/page.tsx:17`, `:53`
- F9: the phone menu says "You chose this yourself" before the settings load. `frontend/components/layout/PhoneMenu.tsx:75-80`
- F9: a new account sees the feed for a moment before the follow step. `frontend/components/layout/MainWrapper.tsx:28-31`
- F10: a failed pin leaves "Not saved." in the edit field of that comment, because both share one mutation. `frontend/components/community-events/Comments.tsx:65`, `:124`
- F10: a big PNG with transparency becomes a JPEG, so clear parts can turn black. `frontend/lib/compressImage.ts:57-66`
- F10: picking files twice during preparation can pass the limit of 4. `frontend/components/compose/PartFields.tsx:44-52`
- F3: two bare `fetch` calls in components, although `lib/fetchFile.ts` exists. `frontend/components/compose/PartFields.tsx:58`, `frontend/components/chat/GifPicker.tsx:37`
- F7: "Something went wrong" is still a fallback text. `frontend/lib/errorText.ts:65`, `frontend/components/compose/Composer.tsx:235`
- F8: news dates use en-US, while most of the app uses en-GB. `frontend/lib/news.ts:25`
- F14: 22 different font sizes in the two CSS files, 38 lines of them half-pixel sizes, and no size variables. `frontend/app/globals.css:1893`
- F14: weight 700 appears 8 times, while DESIGN.md:39 allows 400, 500 and 600. `frontend/app/globals.css:951`, `:1894`, `:3012`
- F14: 10 px corners sit outside the 8, 12 and 16 px scale of DESIGN.md:12. `frontend/components/events/EventRow.tsx:48`
- F12: `EmptyState` is used only by the hidden Connect page. It can go with that page. `frontend/components/shared/EmptyState.tsx:6`
- F1: when a session ends without a log-out, unsent chat messages stay in memory. `frontend/components/auth/AuthGuard.tsx:45-50` against `frontend/hooks/useLogout.ts:21`

## Probed and clean

- F1: no server lists in Zustand outside the hidden leaderboard, which was not read.
- F3: every path in `lib/services` matches a backend route (path level). Session routes use `fetch` by design.
- F7: no em dash in UI text, except one en dash in the hidden leaderboard. No "Sorry" or "Oops".
- F10: post 500, message 5000, collection 50/200, feed 40, topic 2 to 40, community 100/2000, event 255/2000, comment 2000, feedback 5000, username 3 to 30, age 17 and the login and code waits all agree with the server.
- F11: Admin shows "Admins only" to other accounts. Columns explains itself under 1100 px.
- F13: loading shapes wait 200 ms (`frontend/app/globals.css:1999-2000`), and reduced motion is respected (`:3151-3157`).
- F16: searches are keyed by their words, so a late answer cannot replace a newer one.
- F17: a failed chat message stays on screen with "send again". Likes, saves and reposts go back and say so.
- Rules: no `any`, no default export outside `app`, every `dynamic` has `ssr: false` (`EmojiPanel` sets it on a later line, not opened again), and the right column loads nothing under 1160 px.
