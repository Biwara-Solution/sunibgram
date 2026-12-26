# System design — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## Y-01 Nothing limits how many uploads wait in memory, and register reads 25 MB without sign-in

high · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `Y7:backend/src/platform/http/mod.rs:Form::from_request`
- Fix: Semaphore of 16 for forms; register gets its own 4 and an 11 MB limit; 503 when full

## Y-02 A busy Postgres makes every server report itself dead

medium · S · plausible · debt · pass 1 · **disproved**
- Fingerprint: `Y7:backend/src/app/health.rs:status`
- Fix: 200 with the state in the body
- Now: The load balancer of Tencent sends to all servers when all are unhealthy (https://intl.cloud.tencent.com/document/product/214/6097), so 503 is right.

## Y-04 A few stalled uploads of one person refuse the uploads of everyone

medium · S · confirmed · defect · pass 2 · **fixed**
- Fingerprint: `Y7:backend/src/platform/http/mod.rs:reserve`
- Fix: three large forms for each person, 11 MB without an account, and a sender that is quiet for 30 seconds is cut off

## Y-05 The memory for forms does not count the second copy of a video

medium · S · plausible · defect · pass 2 · **fixed**
- Fingerprint: `Y7:backend/src/platform/http/mod.rs:FORMS`
- Fix: 250 and 60 MB in place of 400 and 100

## Y-03 No record says whether a second university shares the feed

low · S · confirmed · debt · pass 1 · **tracked**
- Fingerprint: `Y10:backend/src/features/auth/rules.rs:ENDINGS`
- Fix: the owner decides
- Now: `docs/system_design.md` says that it is not decided, and to decide it before a second university gets in.
