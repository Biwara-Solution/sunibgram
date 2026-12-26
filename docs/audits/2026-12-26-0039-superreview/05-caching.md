# Caching — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## C-01 A second Postgres for reading would bring old copies back, the page says it is ready

medium · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `C3:backend/src/platform/cache/copies.rs:fill`
- Fix: correct the page

## C-02 People you may know can offer a followed person again

low · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `C7:frontend/src/lib/features/people/follow/useFollowUser.svelte.ts:setFollowing`
- Fix: update these lists too

## C-03 Community changes drop search pages that hold nothing about communities

low · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `C2:backend/src/features/communities/community.rs:changed_for`
- Fix: delete changed_for

## C-04 Clear copies deletes values that exist only in Redis

low · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `C9:backend/src/features/admin/clear_cache/mod.rs:KEPT`
- Fix: keep once, login_alert, mark

## C-05 After a crash Redis can bring forgotten copies back

low · S · plausible · debt · pass 1 · **fixed**
- Fingerprint: `C6:docker-compose.yml:redis`
- Fix: appendonly yes
