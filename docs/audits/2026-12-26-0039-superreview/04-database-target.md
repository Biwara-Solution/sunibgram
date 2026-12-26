# Database target — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## Workload

10,000 students, 200,000 posts in the test data, one Postgres. Hot reads: feeds, a post, chats, activity. Redis copies carry most of them.

## Target

The current schema. No table needs another key, a partition or a new copy at these volumes. The sweep added:

- `admin_actions`, kept for a year.
- Checks on the kinds of notices and the answers to events (migration 0003).
- A test that every link has an `ON DELETE` and an index.

## Order

1. Migration 0003 only adds, and runs at the next start.
2. Migration 0004 drops the banner of a profile, which no page showed. A version from before it cannot run on the new tables. The site is not live yet, so nobody goes back.
