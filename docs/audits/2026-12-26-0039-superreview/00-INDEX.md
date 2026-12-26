# Technical debt — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## Clearance

**clear** at the commit that adds this report.

- Open rows: none. Y-03 is tracked in `docs/system_design.md`.
- Saturation: pass 1 had one reader for each domain. Pass 2 had six readers for all domains and found four new at medium. Pass 3 had one reader, for what pass 2 changed and a sample of the rest, and found none at medium. So every domain is saturated at medium, with a smaller last pass than the first.
- Gates: see [the appendix](00-APPENDIX.md).

## Profile

Rust (axum, sqlx) server and Svelte website in one image, Postgres 19, Redis 8, Tencent COS, email over SMTP. One developer, not live yet. Planned for 10,000 students, about 4,000 online. Records read: all `CLAUDE.md`, `DESIGN.md` and `docs/`. Domain 17 (AI) does not apply.

## Top 10

All fixed: Y-01, O-01, F-01, I-01, T-01, T-02, R-01, R-07, E-03, O-06.

## Counts

| Domain | High | Medium | Low | Debt | Defect | Drift |
|---|---|---|---|---|---|---|
| [Performance](01-performance.md) | 0 | 1 | 2 | 3 | 0 | 0 |
| [Scalability](02-scalability.md) | 0 | 3 | 2 | 4 | 1 | 0 |
| [Structure](03-structure.md) | 0 | 2 | 3 | 2 | 3 | 0 |
| [Database](04-database.md) | 0 | 0 | 1 | 0 | 1 | 0 |
| [Caching](05-caching.md) | 0 | 1 | 4 | 3 | 2 | 0 |
| [Infrastructure](06-infrastructure.md) | 1 | 6 | 2 | 4 | 2 | 3 |
| [Frontend](07-frontend.md) | 1 | 6 | 7 | 1 | 12 | 1 |
| [Reliability](08-reliability.md) | 0 | 6 | 2 | 0 | 7 | 1 |
| [Events](09-events.md) | 0 | 3 | 3 | 0 | 6 | 0 |
| [Access](10-access.md) | 0 | 2 | 1 | 0 | 3 | 0 |
| [Operability](11-operability.md) | 1 | 5 | 0 | 3 | 3 | 0 |
| [Tests and guards](12-tests.md) | 0 | 5 | 5 | 7 | 2 | 1 |
| [Records and drift](13-records.md) | 0 | 5 | 6 | 1 | 1 | 9 |
| [Dependencies](14-dependencies.md) | 0 | 2 | 3 | 4 | 1 | 0 |
| [Client delivery](15-client-delivery.md) | 0 | 4 | 3 | 3 | 4 | 0 |
| [System design](16-system-design.md) | 1 | 3 | 1 | 2 | 3 | 0 |
| [Cost](18-cost.md) | 0 | 4 | 1 | 3 | 2 | 0 |

108 findings: 4 high, 58 medium, 46 low. Now: 104 fixed, 3 disproved, 1 tracked.

## Missing guards

All that were filed now have a test: links between tables, counters, files, the race of like and unlike, the copy of someone's data, the live chat lists, the place in a photo.

## System design

Every aspect fits, except one that is unknown (Y-03). See [16-system-design-target.md](16-system-design-target.md).

## Files

- [16-system-design-target.md](16-system-design-target.md), [04-database-target.md](04-database-target.md)
- [00-RANKED.md](00-RANKED.md), [00-APPENDIX.md](00-APPENDIX.md), [the ledger](../superreview-ledger.md)
- One file for each domain: the table above.
