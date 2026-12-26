# Records and drift — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## K-01 The test command points at the Redis of the development app

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `K8:backend/CLAUDE.md:TEST_REDIS_ADDR`
- Fix: another port

## K-02 Privacy is wrong about how long an IP is kept

medium · S · confirmed · drift · pass 1 · **fixed**
- Fingerprint: `K2:frontend/src/lib/features/about/texts/en/privacy.ts:ip-minutes`
- Fix: up to a day

## K-03 Privacy leaves out crash reports and reports you wrote

medium · S · confirmed · drift · pass 1 · **fixed**
- Fingerprint: `K2:frontend/src/lib/features/about/texts/en/privacy.ts:crash-reports`
- Fix: two sentences

## K-04 Privacy says the profile of a private account is hidden

medium · S · confirmed · drift · pass 1 · **fixed**
- Fingerprint: `K2:frontend/src/lib/features/about/texts/en/privacy.ts:private-profile`
- Fix: say what stays visible

## K-05 counts.sql skips four counters

medium · S · confirmed · drift · pass 1 · **fixed**
- Fingerprint: `K8:docs/database.md:counts.sql`
- Fix: one list for both

## K-06 Two absolute rules that the schema breaks

low · S · confirmed · drift · pass 1 · **fixed**
- Fingerprint: `K1:docs/database.md:tables-rules`
- Fix: narrow the words, CHECK on two lists

## K-07 The load rule leaves out that requests with a body do not count

low · S · confirmed · drift · pass 1 · **fixed**
- Fingerprint: `K2:docs/system_design.md:512-requests`
- Fix: one sentence

## K-08 Privacy says KLIPY is only in messages

low · S · confirmed · drift · pass 1 · **fixed**
- Fingerprint: `K2:frontend/src/lib/features/about/texts/en/privacy.ts:klipy`
- Fix: posts and messages

## K-09 Pointers for photo sizes name the wrong file

low · S · confirmed · drift · pass 1 · **fixed**
- Fingerprint: `K8:frontend/CLAUDE.md:photo-sizes`
- Fix: files.rs

## K-10 Committed Claude settings are of another machine

low · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `K7:.claude/settings.json:permissions`
- Fix: untrack two files, remove lines

## K-11 Closing and deleting an account need Redis, and no page says so

low · S · confirmed · drift · pass 2 · **fixed**
- Fingerprint: `R11:docs/system_design.md:without-redis`
- Fix: one sentence
