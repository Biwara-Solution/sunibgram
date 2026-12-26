# Cost — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## M-01 Writing the form type in capitals skips the daily upload quota

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `M6:backend/src/platform/http/layers.rs:is_form`
- Fix: compare without regard to capitals; charge every body

## M-03 Sign-in alerts do not count toward the daily mail limit

medium · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `M6:backend/src/features/auth/login/mod.rs:alert`
- Fix: a daily total for alerts

## M-04 A file whose clean-up fails stays in storage for good

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `M5:backend/src/platform/files.rs:Files::drop`
- Fix: note it in deleted_files

## M-02 The traffic limit covers only the CDN, both buckets also answer directly

medium · M · plausible · debt · pass 1 · **fixed**
- Fingerprint: `M4:docs/GOING_LIVE.md:step 3`
- Fix: guide: private photo bucket behind the CDN

## M-05 Nothing tells the owner that storage or traffic grows

low · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `M8:docs/GOING_LIVE.md:step 4`
- Fix: guide: spending and usage alarm

## Noted, lower value

- Old releases stay in the image registry until somebody deletes them.
