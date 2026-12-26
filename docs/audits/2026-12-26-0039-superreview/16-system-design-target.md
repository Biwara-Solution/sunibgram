# System design target — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

| Aspect | Verdict | Why |
|---|---|---|
| Style and cut | fits | One program and a static site, for one developer |
| Data ownership | fits | One app writes Postgres, Redis and both buckets |
| Request chains | fits | Email, notices and deleted files wait in a queue |
| Consistency | fits | Counters, blocks, follows and reports each change in one transaction |
| Read and write paths | fits | Copies in Redis carry the heavy reads |
| Scaling | fits | More of the same server. Postgres is the first limit |
| Failure domains | fits | After Y-04 and Y-05 |
| Interfaces | fits | The website ships with the server, and an old tab says so |
| Integrations | fits | WebSocket, a mail queue, jobs |
| Tenancy | unknown | Y-03: the owner decides whether a second university shares the feed |
| Trust | fits | The server decides who sees what, in one place |
| Records | fits | `docs/system_design.md` matches the code |

## Target

The design stays as it is. No step is owed.
