# Events — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## E-01 A message that arrives during the first load never appears

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `E8:frontend/src/lib/features/messages/chatCache.ts:addMessage`
- Fix: cancel, then invalidate

## E-02 The app cannot notice a dead live connection

medium · S · plausible · defect · pass 1 · **fixed**
- Fingerprint: `E8:frontend/src/lib/platform/live/liveSocket.ts:connectNow`
- Fix: reconnect on online and after a minute hidden

## E-03 The email about a deleted or closed account is lost when Redis is away

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `E1:backend/src/features/auth/delete_account/mod.rs:delete_due`
- Fix: queue before commit

## E-04 A follow request can exist that its receiver never sees

low · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `E1:backend/src/features/people/follow/mod.rs:follow`
- Fix: notice in the same transaction

## E-05 Email workers spin when Redis answers with an error

low · S · plausible · defect · pass 1 · **fixed**
- Fingerprint: `E4:backend/src/platform/mail.rs:work`
- Fix: log and wait

## E-06 Eleven open tabs close each other for ever

low · S · confirmed · defect · pass 2 · **fixed**
- Fingerprint: `E8:backend/src/platform/live.rs:MOST_OF_ONE`
- Fix: say "replaced", and that tab waits until somebody looks at it

## Noted, lower value

- A form refused because the server is full still counts for the daily upload limit.
