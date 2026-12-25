# CLAUDE.md: frontend

The website of Sunibgram. Read this and [DESIGN.md](../DESIGN.md) before you change a screen.

| Part | Used here |
|---|---|
| Framework | Svelte 5 with runes, SvelteKit as a static website, TypeScript strict |
| Look | `src/styles/`: named classes, one file for each part of the app. `app.css` puts them in order, the public pages load theirs in `routes/about`, `admin.css` is for the admin |
| Data from the server | TanStack Query |
| Forms | TanStack Form with Zod |
| Sign-in | The access token lives in memory, the session in the httpOnly cookie `sid` |
| Live events | One WebSocket, `lib/platform/live` |

There is no Node server. `npm run build` makes files, and the backend gives them out. Do not add a store library, Axios, an icon package or a component package.

## Folders

```
src/routes/                         addresses: they only put features together
src/lib/ui/                         buttons, windows, menus, icons: know no feature
src/lib/platform/                   requests, errors, live connection, session, lists: know no feature
src/lib/features/<feature>/
  <use case>/                       its components, hook, request and types together
  <what they share>.ts              for example posts/threadCache.ts
tests/<feature>/<use case>/         small tests
tests/browser/<feature>/            clicks through a running app
```

`tests/structure.test.ts` checks: 400 lines for a file at most, no folder named `utils`, `helpers`, `common`, `shared` or `misc`, `ui` and `platform` know no feature, and `routes` has only files that SvelteKit asks for.

## Rules

- There is no formatter, by choice. Turn off format on save, and write like the lines around yours.
- No `any`. No `fetch()` in a component: requests go through `platform/api`, which adds the token, renews it once on a 401 and throws an `ApiError`. Status 0 means the server was not reached.
- No `$state` for data from the server. It comes from a query.
- Colours come from the variables in `styles/base.css`, never as a fixed value. Phone rules come after the base rules.
- Every list and page needs: loading, empty, failed with "Try again", and not allowed where that can happen.
- Texts for errors come from `errorText(error, 'What failed.')`. It picks them by the code of the server. Never show the message of the server.
- A like, repost, save or follow shows at once and goes back when it fails.
- A message (toast) lies behind an open window. Show an error inside the window.
- A button that turns `disabled` while it saves loses the keyboard focus. Use `offWhile` from `ui/form`.
- **In `onSuccess` of a mutation, do not read a value that the change itself flips, or a prop of a window that has closed by then.** Take the value out before you send. Svelte reads it at that moment, not from when the button was pressed.

## Lists of posts

- Change a post only through `posts/threadCache.ts`. It finds the post in every list. `removePost` gives back a function that undoes it.
- `posts/list` unloads posts that are far away, keeps their height, and brings people back to the same place.
- Give each new list a `seenIn` value, so Insights knows where a post was seen.
- Photos: pass `width` and `height` from the server, and take the small copies from `platform/photos/photo.ts`. The sizes are the ones of `backend/src/platform/files.rs`.
- `compressImage.ts` draws every JPEG again before the upload. That also removes the place where it was taken, so do not skip it.

## Public pages

`features/about` and `routes/[[lang=language]]/about`. They become HTML at build time, so they work without JavaScript and search engines read them. The rules for their look are in [DESIGN.md](../DESIGN.md), "Public pages".

- All words are in `about/texts/en` and `texts/id`, with the same parts in both. A test compares them.
- A new page: a text file in both languages, a route, and its link in `texts/*/site.ts`. The menu, the footer and the sitemap read that list. A test fails when a page is missing there. Add it to `static/llms.txt` too.
- The language comes from the address, with `languageOf(page.url)` and not from `page.params`: the server also shows the front page at `/` and `/id`.
- The demo is the real app at `/about/demo`. `demo/sampleServer.ts` answers in place of the server and keeps the frame from touching the storage, the history or the keyboard focus of the page around it. `demo/play*.ts` press the buttons, `demo/sample*.ts` have the people and posts.
- **A new request in the app that a demo reaches needs an answer in `sampleServer.ts`**, and a changed label or class in the app can stop a scene. The console then says `Demo, <scene>:`.
- `static/share-en.png` and `share-id.png` are pictures of the front page for links in chats. Take them again when its top changes.

## Commands

```bash
npm run dev            # http://localhost:3000, sends /api and /ws to the backend on 8080 (API_URL changes that)
npm run check          # types
npm run lint
npm test
npm run build && npm run size
npm run test:browser   # needs the whole app: docker compose up --build
```

`PUBLIC_KLIPY_API_KEY` is the only setting, in `.env` or as a build argument of Docker. Without it there is no button for GIFs. It is fixed when the website is built.
