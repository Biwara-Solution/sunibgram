# Client delivery — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Summary

12 findings after merging doubles: 1 high, 9 medium, 2 low.

## Findings

### W-01 — The emoji picker ships in the first load of every page

- **Severity:** high · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `W2:frontend/components/compose/emojipanel.tsx:EmojiPanel`
- Anchor: `EmojiPanel` (`frontend/components/compose/EmojiPanel.tsx`)
- Evidence: `frontend/components/compose/EmojiPanel.tsx:4`, `frontend/components/compose/EmojiPanel.tsx:8-11`, `frontend/components/compose/EmojiPanel.tsx:41-42`, `frontend/components/compose/PartFields.tsx:6`, `frontend/components/layout/MainWrapper.tsx:6`, `frontend/.next/server/app/index.html` (script `static/chunks/fcfb803e-a94f243c68f64f34.js`)
- Cost: W2. The static import of the enums `EmojiStyle` and `Theme` defeats the `dynamic()` four lines below it. The chunk is 302,705 bytes, 73 KB gzip. That is 24% of the 308 KB gzip on `/`. `/login` and `/about` load it too. At an assumed 1.6 Mbps it adds about 0.4 s before a first visit can hydrate. Build of 2026-12-24 17:05, commit ef87a49.
- Fix: use `import type { EmojiStyle, Theme }` and pass the string values with a cast (`'native' as EmojiStyle`), or move the configured picker into its own file and load that file with `dynamic`.
- Guard: a size budget on the shared chunks, or a lint rule that allows only type imports of `emoji-picker-react`.

### W-02 — Every post on screen sends extra route requests to the Next server

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `W1:frontend/components/post/postparts.tsx:PostHead`
- Anchor: `PostHead` and `PostPhoto`
- Evidence: `frontend/components/post/PostParts.tsx:31-38`, `frontend/components/post/PostParts.tsx:61-73`, `frontend/node_modules/next/dist/client/components/links.js` (`handleIntersect`, `onLinkVisibilityChanged`), `frontend/node_modules/next/dist/client/components/segment-cache/scheduler.js:384-402`, `frontend/node_modules/next/dist/client/components/segment-cache/cache.js:982-994`, `frontend/node_modules/next/dist/client/components/segment-cache/cache.js:300-303`, `frontend/node_modules/next/dist/build/define-env.js:198`
- Cost: W1, W11. No `Link` in the app sets `prefetch`. In production each distinct dynamic URL that comes near the viewport sends one `/_tree` request. A plain post sends up to 2 (profile, thread), a community post 3, a quote up to 2 more. The routes have no `loading.tsx`, so no page content is prefetched. Reading 100 posts can send 200 or more requests to the Next server beside about 5 feed requests, on campus Wi-Fi and with 1,000 students online.
- Complexity: O(p) route requests for p posts seen, 2 to 5 each, p unbounded → O(1)
- Fix: set `prefetch={false}` on the links inside posts, person rows and chat rows. Decide it together with the next finding.
- Guard: a browser test that counts `next-router-prefetch` requests while scrolling two feed pages.

### W-03 — The "Show new posts" bar pushes the feed down

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `W4:frontend/app/page.tsx:.new-posts`
- Anchor: `.new-posts` in `HomePage`
- Evidence: `frontend/app/page.tsx:24-31`, `frontend/app/globals.css:1740-1745`, `frontend/app/globals.css:360-365`, `frontend/hooks/useFeedNewCount.ts:20`, `DESIGN.md:98`, `DESIGN.md:100`
- Cost: W4, rules "Nothing jumps" and "New posts wait". The count refreshes every 3 minutes. When it leaves zero, an in-flow bar appears above the list. At the top of the page all posts move down by the height of the bar, under the reader's thumb. Further down, only the browser's scroll anchoring hides it.
- Fix: show the bar without taking space: a zero-height sticky holder with the button placed over the list.
- Guard: a layout-shift check that changes the count from 0 to 1.

### W-04 — Every loaded message renders again on each typing event

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `W9:frontend/components/chat/messages.tsx:Messages`
- Anchor: `Messages`
- Evidence: `frontend/components/chat/Messages.tsx:86-130`, `frontend/components/chat/Messages.tsx:150-172`, `frontend/components/chat/Message.tsx:73-75`, `frontend/components/chat/Conversation.tsx:191`, `frontend/components/chat/Conversation.tsx:260`, `frontend/lib/services/chat.ts:145`
- Cost: W9, W10. `Message` is memoised, but `under(m)` passes a new element as `children` each time, so the memo never holds for a normal message. Each typing start or stop, reaction and new message redraws the whole history, including its mention parsing. Messages load 40 at a time and are never unloaded. No React Compiler is installed to change this.
- Complexity: O(n) message renders per event, n = loaded messages, unbounded → O(1)
- Fix: move the content of `under` into `Message` with plain props, or return `null` when there is no status and no reaction. Put the typing line in its own component that reads the store.
- Guard: a render-count test: one typing event renders zero `Message` components.

### W-05 — Uploaded photos have no cache lifetime

- **Severity:** medium · **Effort:** S · **Confidence:** plausible · **Kind:** debt · **Status:** new
- **Fingerprint:** `W8:backend/infrastructure/storage/cos_client.go:COSStorage.Upload`
- Anchor: `COSStorage.Upload`
- Evidence: `backend/infrastructure/storage/cos_client.go:85-92`, `backend/application/usecase/storage/storage_service.go:69`, `docs/GOING_LIVE.md` (section 3)
- Cost: W8. Object names hold a new UUID, so the content never changes, but `PutObject` sends no `CacheControl`. Without one the browser guesses a lifetime from the age of the file, so new photos are checked again soon. The feed shows mostly new photos and the same avatars all day, so repeat visits pay a round trip per photo.
- Fix: set `CacheControl` to `public, max-age=31536000, immutable` for the media bucket and a private policy for the private bucket.
- Guard: a unit test on the `PutObjectInput`.
- Settle: read the `Cache-Control` header of one photo from the live media domain. A bucket or CDN rule outside the repository may already add it.
- **Also seen by:** cost.

### W-06 — Public and sign-in pages load the whole signed-in app frame

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `W2:frontend/app/layout.tsx:MainWrapper`
- Anchor: `MainWrapper`
- Evidence: `frontend/app/layout.tsx:4`, `frontend/app/layout.tsx:24-26`, `frontend/components/layout/MainWrapper.tsx:5-12`, `frontend/components/layout/MainWrapper.tsx:14`, `frontend/components/layout/MainWrapper.tsx:35`, `frontend/.next/server/app/about.html`, `frontend/.next/server/app/login.html`
- Cost: W2, W7. The root layout statically imports the composer, onboarding, sidebar, right panel and live socket, then returns bare children for `/about`, `/login`, `/signup` and `/forgot-password`. The static About page references 288 KB gzip of JS. React, Next and the router chunk are about 124 KB of that and the emoji chunk is 73 KB. Most of the remaining 90 KB is app code. These are the first pages a new student sees.
- Fix: use route groups, with a public layout and a signed-in layout that holds `MainWrapper`. Load `ComposerWindow` with `dynamic(..., { ssr: false })` when `target` is set, as frontend/CLAUDE.md asks for late windows.
- Guard: a per-route JS budget for `/about` and `/login`.

### W-07 — The session request waits for all JavaScript

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `W1:frontend/components/auth/authguard.tsx:AuthGuard`
- Anchor: `AuthGuard`
- Evidence: `frontend/components/auth/AuthGuard.tsx:24-43`, `frontend/components/auth/AuthGuard.tsx:52-59`, `frontend/lib/auth/refreshClient.ts:33-36`, `frontend/app/auth/refresh/route.ts:27-46`, `frontend/hooks/usePostList.ts:73`, `frontend/app/layout.tsx:15-22`
- Cost: W1, W3. A cold open runs HTML, then 308 KB gzip of JS, then `/auth/refresh` (browser to Next to Go), then the feed, then the photos. Only a logo shows until the refresh answers. The feed does need the token, but the refresh does not need the bundle. It costs one avoidable serial round trip plus two server hops on every full page load.
- Complexity: d = 5 serial steps to the first photo → 4, with the refresh overlapping the JS download
- Fix: start `fetch('/auth/refresh')` from the existing inline head script on signed-in paths, and let the first `refreshOnce()` use that promise.
- Guard: a browser test that `/auth/refresh` starts before the main chunks finish.

### W-08 — Opening a post or profile waits for a server render of a client-only page

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `W7:frontend/app/thread/[id]/page.tsx:PostPage`
- Anchor: `PostPage` (`/thread/[id]`), and the other 11 dynamic routes
- Evidence: `frontend/app/thread/[id]/page.tsx:1`, `frontend/app/thread/[id]/page.tsx:31-39`, `frontend/app/profile/[userId]/page.tsx:1-14`, `frontend/hooks/useThread.ts:22-23`, `frontend/.next/prerender-manifest.json` (`dynamicRoutes` is empty), `frontend/node_modules/next/dist/docs/01-app/02-guides/prefetching.md` ("Prefetching static vs. dynamic routes")
- Cost: W7, W1. `useThreadChain` keeps the post from the feed "so the post is there before the server answers". The page cannot mount before Next answers a request for a page that holds no server data. No `loading.tsx` exists, so a tap on a post shows nothing for one full round trip. This is the most common move in the app.
- Fix: wrap each client page in a small server page that can be cached (`generateStaticParams` returning an empty list), or add `loading.tsx` with the post skeleton for an instant response. Check the choice against the pinned docs, because it changes what a prefetch downloads.
- Guard: a browser test that delays the route response and expects the known post or a skeleton within 100 ms.

### W-09 — Profile, community and own-feed pages load posts only after the header

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `W1:frontend/components/profile/profileview.tsx:ProfileView`
- Anchor: `ProfileView`, `CommunityView`, `FeedPage`
- Evidence: `frontend/components/profile/ProfileView.tsx:46-48`, `frontend/components/profile/ProfileView.tsx:212`, `frontend/components/profile/ProfileView.tsx:361`, `frontend/app/feeds/[id]/page.tsx:83-84`, `frontend/components/community/CommunityView.tsx:54`, `frontend/components/events/EventView.tsx:29-30`, `frontend/components/events/EventView.tsx:218`, `frontend/components/columns/ColumnPosts.tsx:67-73`, `frontend/components/columns/ColumnPosts.tsx:81-87`
- Cost: W1. The posts request needs only the id from the address, yet it starts after the header request finishes. Columns already loads the same feed and profile lists without it. Each open costs one extra round trip, on top of the route request above.
- Complexity: d = 2 serial API requests → 1
- Fix: call the posts hook in the outer component beside the header query and pass the result down. Keep the locked, blocked and "Members only" views as they are, and first check that each posts endpoint refuses on its own.
- Guard: a test that both requests start in the same tick.

### W-10 — PostList never takes a post out of the page

- **Severity:** medium · **Effort:** L · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `W10:frontend/components/feed/postlist.tsx:PostList`
- Anchor: `PostList`
- Evidence: `frontend/components/feed/PostList.tsx:135-141`, `frontend/app/globals.css:3137-3142`, `DESIGN.md:97`, `frontend/components/post/PostCard.tsx:55`, `frontend/components/post/PostMenu.tsx:58-67`, `frontend/components/post/PostParts.tsx:27`
- Cost: W10, rule "Keep about 20 posts in the page". `content-visibility: auto` skips layout and paint, but every loaded post stays mounted. After 10 pages that is 200 cards. Each card keeps its DOM, two menus and about 10 mutation observers. For You continues with older posts, so there is no upper limit. Memory and page-append work grow through a long visit on a mid-range phone, which DESIGN.md calls the most important part of the app.
- Complexity: O(n) mounted cards, n = posts scrolled, unbounded → O(1), about 20
- Fix: render an empty `Slot` with its last measured height for posts far from the screen, using one shared `IntersectionObserver`. Keep "Read all" and edit state outside the card. Keep `data-post-id` on the slot, because scroll restore reads it.
- Guard: a browser test that scrolls 10 pages, expects at most about 30 `article.post`, then checks that Back returns to the same pixel.

### W-11 — No budget would notice a doubled first load

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `W12:frontend/package.json:frontend/package.json`
- Anchor: `frontend/package.json` scripts
- Evidence: `frontend/package.json:5-11`, `.github/workflows/` (only `deploy.yml`)
- Cost: W12. Nothing checks bundle size and nothing reports Web Vitals. The 73 KB emoji leak passed every gate.
- Fix: a script that sums the gzip size of the scripts in the prerendered HTML and fails above a limit. Today: `/` 308 KB, `/login` 314 KB, `/signup` 322 KB, `/explore` 313 KB, `/messages` 308 KB, `/about` 288 KB, without polyfills.
- Guard: the script itself, run after `next build`.

### W-12 — Chat photos download at full size for a 240 px box

- **Severity:** low · **Effort:** M · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `W3:frontend/components/chat/message.tsx:Photos`
- Anchor: `Photos` in `Message.tsx`
- Evidence: `frontend/components/chat/Message.tsx:36-46`, `frontend/app/globals.css:3459-3472`, `backend/application/usecase/storage/small_copies.go:24-32`, `frontend/lib/compressImage.ts:7-18`
- Cost: W3, rule "Photos: offer 320, 640, 1080 and full size". Chat has no small copies, so each photo loads the stored file, up to 1,920 px and a target of 800 KB, into a box of 240 by 160 or 160 by 120. Ten photos in a conversation can cost several MB on mobile data.
- Fix: make a 640 px copy for the `chat` prefix and return its signed address beside the full one. The client cannot build that address itself, because private files are signed.
- Guard: extend `small_copies_test.go`, which today expects no copies for `chat`.

## Noted, lower value

- `frontend/components/shared/Avatar.tsx:25`: Radix Avatar starts a `new Image()` on mount (`frontend/node_modules/@radix-ui/react-avatar/dist/index.mjs`), so avatars are never lazy and the initials show first. Copies are 128 px, so each is small.
- `frontend/components/post/PostMedia.tsx:30`: each mounted feed video asks for metadata, also far from the screen, and has no poster.
- `frontend/hooks/useFeedNewCount.ts:13-23`: asks for the new count straight after the first page and on each return to Home. `frontend/components/columns/ColumnPosts.tsx:126-128` avoids this.
- `frontend/hooks/useInfiniteScroll.ts:40`: people, media, chat and event lists load 240 px before the end, against four screens for posts.
- `frontend/components/shared/EndlessList.tsx:51-61` and `frontend/components/shared/MediaGrid.tsx:15`: all loaded rows stay mounted. A person may follow thousands.
- `frontend/components/chat/Message.tsx:88`: a 1,600 ms background fade from script. DESIGN.md allows 200 ms, and the reduced-motion CSS does not stop script animations.
- `frontend/components/feed/PostList.tsx:129-134`: the offline line appears above the posts and moves them.
- `frontend/components/layout/RightPanel.tsx:35`: "People you may know" shows nothing while loading, then pushes the events section down.
- `frontend/lib/api.ts:34-35`: if `NEXT_PUBLIC_API_URL` is another origin, each new address needs a CORS preflight. The planned value is outside the repository.

## Probed and clean

- W3: post, event and community images. `srcSet`, `sizes`, `fetchPriority` and eager loading of the first posts are present (`PostMedia.tsx`, `EventTop.tsx`, `CommunityView.tsx`).
- W4: photo space. Width, height and aspect ratio are reserved; banners have fixed heights.
- W5: one family through `next/font`, self-hosted and subset, 37 KB preloaded, `display: swap` (`app/layout.tsx:7`).
- W6: only the inline theme script is in the head by hand; no third-party scripts. The main stylesheet is 15 KB gzip.
- W8: script and style names are hashed; Next `compress` is on in the build config; the API compresses (`backend/cmd/bootstrap/server.go:46`). There is no service worker.
- W9: `PostCard` is memoised and `threadCache.ts` keeps unchanged objects. Store selectors return stable values.
- W11: search, mentions and chat search are debounced or cheap; typing in a chat stays inside `MessageField`; scroll position is saved on leave, not per scroll event.
- W2, others: recharts loads only on the hidden Leaderboard route; the cropper is dynamic; zod loads on form routes.
- Scrolling rules 2, 3, 4, 7, 9, 13: four-screen margin, `cancelRefetch: false`, server cursor, duplicate filter, restore by post and offset, and a stop on a failed page (`PostList.tsx`, `usePostList.ts`, `listPlaces.ts`). Read, not run.
- Scrolling rules 11 and 12: muted, one at a time, reduced motion respected; skeletons appear after 200 ms.
- frontend/CLAUDE.md "Lists of posts": every list opened passes `seenIn`.

## Not applicable

- None. All twelve probes apply.
