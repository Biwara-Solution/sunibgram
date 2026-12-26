# Client delivery — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## W-01 A missing hashed file is answered 404 with keep for a year

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `C7:backend/src/app/site.rs:website`
- Fix: long lifetime only for success or 304, no-store otherwise

## W-02 A public page opened with a slash at the end has no styles and no script

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `W8:backend/src/app/site.rs:page`
- Fix: redirect to the address without the slash

## W-03 Windows that load on demand do nothing in a tab older than the last deploy

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `W2:frontend/src/hooks.client.ts:vite:preloadError`
- Fix: one listener that says so with a Reload button

## W-04 The first load of the app is 87 files in two waves

medium · M · plausible · debt · pass 1 · **fixed**
- Fingerprint: `W1:frontend/build/200.html:modulepreload`
- Fix: HTTP/2 in GOING_LIVE; name the files of Home in 200.html
- Now: `200.html` names all files of Home, and HTTP/2 is in the guide.

## W-05 The font is asked for late and moves the text

low · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `W5:frontend/src/hooks.server.ts:preload`
- Fix: preload the latin font

## W-06 Every page waits for the styles of the public pages

low · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `W6:frontend/src/styles/app.css:about`
- Fix: import them in the about layout and demo

## W-07 People you may know pushes the events down

low · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `W4:frontend/src/lib/features/explore/suggest-people/PeopleYouMayKnow.svelte:people`
- Fix: loading shape while pending
