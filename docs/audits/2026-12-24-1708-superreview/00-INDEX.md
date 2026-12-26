# Technical debt — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Clearance

**not clear.**

- Open rows at or above medium: 123.
- Open rows below that without a decision: 31.
- Saturation: every domain ran once. The repeat passes come after the fixes, on the fixed code.
- Gates: one flaky backend test.
- In-flight paths: none.

## Profile

Go and Fiber backend, Next.js frontend, PostgreSQL 16, Redis 7, Tencent COS, SMTP. One developer, no users yet. Goal: 1,000 students online, 95 of 100 feed requests under 200 ms. Records read: the three `CLAUDE.md` files, `DESIGN.md`, `docs/GOING_LIVE.md`. 17 of 18 domains apply.

## Top 10 next

1. **B-01** One small request from any student stops the server for everyone.
2. **B-02** A 54-byte picture does the same.
3. **T-01** Private posts reach strangers.
4. **T-02** Anyone on the internet can copy all profiles.
5. **T-03** A block does not stop new text.
6. **R-01** Removed photos stay public, against the Privacy page.
7. **D-01** Unsent messages stay readable for the operator, against the Privacy page.
8. **T-05** A fake login page could be served from the photo address.
9. **T-04** A visitor can be moved into an account of an attacker.
10. **D-02** People with a capital in their name never hear about mentions.

## Counts

| Domain | Critical | High | Medium | Low | Debt | Defect | Drift |
|---|---|---|---|---|---|---|---|
| Performance | 0 | 1 | 7 | 2 | 10 | 0 | 0 |
| Scalability | 0 | 3 | 7 | 1 | 10 | 1 | 0 |
| Structure | 0 | 0 | 5 | 4 | 6 | 1 | 2 |
| Database | 0 | 2 | 6 | 1 | 0 | 9 | 0 |
| Caching | 0 | 0 | 6 | 3 | 2 | 6 | 1 |
| Infrastructure | 0 | 1 | 3 | 2 | 5 | 1 | 0 |
| Frontend | 0 | 2 | 8 | 2 | 2 | 10 | 0 |
| Reliability | 0 | 5 | 5 | 0 | 0 | 10 | 0 |
| Events | 0 | 0 | 5 | 2 | 1 | 6 | 0 |
| Access | 2 | 3 | 6 | 0 | 1 | 10 | 0 |
| Operability | 0 | 2 | 6 | 0 | 6 | 2 | 0 |
| Tests and guards | 0 | 6 | 3 | 0 | 8 | 1 | 0 |
| Records and drift | 0 | 0 | 6 | 2 | 0 | 0 | 8 |
| Dependencies | 2 | 0 | 3 | 6 | 9 | 2 | 0 |
| Client delivery | 0 | 1 | 9 | 2 | 10 | 2 | 0 |
| System design | 0 | 2 | 2 | 1 | 4 | 1 | 0 |
| Cost | 0 | 2 | 2 | 3 | 6 | 1 | 0 |

## Missing guards

1. A push workflow in which skipped database tests fail.
2. A route test: every admin route refuses a normal user.
3. A layer import test.
4. A catalogue test for file and count columns in account deletion.
5. A check that refuses to empty a Redis that is not a test server.
6. A query-count test for feeds.

## Files

- [System design target](16-system-design-target.md)
- [Database target](04-database-target.md)
- [Structure target](03-structure-target.md)
- [Performance](01-performance.md)
- [Scalability](02-scalability.md)
- [Scalability](02-scalability-2.md)
- [Structure](03-structure.md)
- [Database](04-database.md)
- [Database](04-database-2.md)
- [Caching](05-caching.md)
- [Infrastructure](06-infrastructure.md)
- [Frontend](07-frontend.md)
- [Frontend](07-frontend-2.md)
- [Reliability](08-reliability.md)
- [Reliability](08-reliability-2.md)
- [Events](09-events.md)
- [Access](10-access.md)
- [Access](10-access-2.md)
- [Operability](11-operability.md)
- [Tests and guards](12-tests.md)
- [Records and drift](13-records.md)
- [Dependencies](14-dependencies.md)
- [Client delivery](15-client-delivery.md)
- [System design](16-system-design.md)
- [Cost](18-cost.md)
- [Ranked list](00-RANKED.md)
- [Appendix](00-APPENDIX.md)
- [Appendix](00-APPENDIX-2.md)
