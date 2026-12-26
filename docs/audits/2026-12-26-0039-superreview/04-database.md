# Database — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## D-01 Membership is asked before the upload and not again at the save

low · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `D11:backend/src/features/posts/create_post/mod.rs:check_member-before-store_all`
- Fix: ask again in the transaction
