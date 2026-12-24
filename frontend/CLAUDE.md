# CLAUDE.md: Sunibgram frontend

Read this and [DESIGN.md](../DESIGN.md) before you change a screen. For anything that is special to Next.js, read the guide in `node_modules/next/dist/docs/` first: this version differs from older ones.

---

## Stack

| Layer | Used here |
|---|---|
| Framework | Next.js 16 (App Router), React 19, TypeScript strict |
| Look | One stylesheet, `app/globals.css`, with named classes and colour variables. The admin has `app/admin/admin.css` |
| Server state | TanStack Query v5 |
| Client state | Zustand |
| Forms | React Hook Form + Zod |
| Sign-in | Our own tokens. The access token lives in memory, the session in the httpOnly cookie `sid` |
| Live events | One WebSocket (`lib/liveSocket.ts`, opened by `hooks/useLiveEvents.ts`) |

Do not add Redux, SWR, Axios, NextAuth, an icon package or a component package.

---

## Rules

- There is no formatter. Keep the style of the file, and turn off format on save.
- A page (`app/**/page.tsx`) owns one address. Parts live in `components/<feature>/`, data in `hooks/`, requests in `lib/services/`.
- No `any`. No `fetch()` in a component. No `useState` for data from the server. Named exports.
- Colours come from the variables in `globals.css`, never as a fixed value. Phone rules come after the base rules.
- Every list and page needs: loading, empty, failed with "Try again", and not allowed where that can happen.
- Texts for errors come from `errorText(error, "What failed.")` in `lib/errorText.ts`. Never show the text of the server directly.
- A like, repost, save or follow shows at once and goes back when it fails.
- A window that loads later uses `dynamic(() => import(...), { ssr: false })`. Without `ssr: false` the whole page disappears for a moment the first time it opens, and the focus is lost.
- A message (toast) lies behind an open window. Show an error inside the window instead.
- A button that turns `disabled` while it saves loses the keyboard focus. Check `isPending` in the handler instead.
- The photo of the signed-in person comes from `useMyProfile()`, never from `authStore`.

---

## Reuse before you write

| Need | Use |
|---|---|
| Page frame with title, back button and phone bar | `components/layout/Page.tsx` |
| Window, question with two buttons | `Modal`, `DialogShell`, `Ask` in `components/ui/Modal.tsx` |
| Menu, empty state, switch, icons | `components/ui/{Menu,Empty,Switch,icons}.tsx` |
| List of posts | `components/feed/PostList.tsx` with `hooks/usePostList.ts` |
| One post, a quoted post, a hidden post | `components/post/{PostCard,QuotedPost,PostHidden}.tsx` |
| Any other endless list | `components/shared/EndlessList.tsx` |
| Person in a list, follow button, photo | `components/shared/{PersonRow,FollowButton,Avatar}.tsx` |
| Banner or avatar upload | `components/shared/BannerField.tsx`, `components/profile/PhotoField.tsx` |
| Admin list, filters, side sheet | `components/admin/{List,parts,ReportSheet}.tsx` |
| Dates of events, times and counts | `lib/eventTime.ts`, `lib/utils.ts` |

The Leaderboard and Connect pages are hidden, not removed. Nothing links to them, and they still have the old look.

---

## Lists of posts

- Change a post in the cache only through `lib/threadCache.ts`. It finds the post in every list. `changePosts` and `removePost` return a function that puts everything back.
- `PostList` unloads posts that are far away and keeps their height. `lib/listPlaces.ts` brings people back to the exact place.
- Give each new list a `seenIn` value, so Insights knows where a post was seen.
- Photos: pass `width` and `height` from the server, and take the small copies from `lib/photo.ts` (`photoSizes` for `srcSet`, `smallPhoto` for one size). A new upload type needs its sizes in `backend/application/usecase/storage/small_copies.go`.
- `lib/compressImage.ts` draws every JPEG again before the upload. That also removes the place where it was taken, so do not skip it.

---

## Requests

- `lib/api.ts` adds the token, renews it once on a 401, and throws `ApiError {message, status}`. Status 0 means the server was not reached.
- A failed renewal signs people out only when the server says the session has ended, not when it cannot be reached.
- A tap on a post or a profile waits for one answer of the Next server. The line at the top shows it. There is no `loading.tsx` on purpose: keeping each post page ready would fill the disk of the server.
- The names of the server differ from ours in places. Map them in `lib/services/`, not in a component.
- Lists give `meta.next_cursor`; it is missing on the last page.
- The addresses are in `backend/webapi/router/`, one folder for each feature. They are not copied here, because a copy goes out of date.

---

## Environment

```env
NEXT_PUBLIC_API_URL=http://localhost:8080
NEXT_PUBLIC_SOCKET_URL=http://localhost:8080
API_URL=http://localhost:8080
NEXT_PUBLIC_APP_URL=
NEXT_PUBLIC_KLIPY_API_KEY=
```

`NEXT_PUBLIC_*` values are fixed when the app is built, so Docker needs them as build arguments. `API_URL` is read by the Next.js server for signing in. `NEXT_PUBLIC_APP_URL` is the address in shared links (empty: the address of the page). Without the Klipy key the GIF button is not shown.
