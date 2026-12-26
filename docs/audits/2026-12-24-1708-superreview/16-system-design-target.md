# System design target — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Basis

The modular single backend stays. No broker, search engine or extra service is needed for 1,000 people online.

## Material

- style and cut · one Go server and one Next.js server, plus Postgres and Redis · fits · none · deployables, commit history, bootstrap wiring
- data ownership · backend owns all stores, but sessions live only in the cache · change · sessions finding · connections, migrations, key builders
- request chains · short, with slow work after the answer · fits · none · feed, chat send, login, upload, refresh
- consistency · one transaction for counters; password and sessions split across two stores · change · sessions finding · auth, deletion, verification, chat
- read and write paths · bounded feed query with short shared caches; unused replica split · overbuilt (the split only) · read/write split finding · `for_you.go`, `db.go`
- scaling · servers, sockets and jobs can multiply; the mailbox cannot · change · mailbox finding · hub, scheduler, pools, email
- failure domains · Redis loss is handled for reads, not sign-in; jobs share the write pool · change · sessions, jobs and mailbox findings · breaker, limiter, health, scheduler
- interfaces · one unversioned API with one client, errors matched by sentence · change · error contract finding · error helper, `errorText.ts`, live events
- integrations · push for chat, slow polling for counts, queue for mail · fits · none · polling hooks, hub, mail worker
- tenancy · single tenant · fits · none · not applicable, one university
- trust · backend decides access; the session cookie is handled by two servers and page code · change · session id finding · middleware, Next handlers, store
- records · layers well described, live topology not · change · going-live finding · `docs/`, `CLAUDE.md` files
- production proxy, managed database and Redis settings · outside the repository · unknown · going-live finding · settle by reading the proxy file and the Redis policy on the new server

Changes for the target:
- Sessions in Postgres with Redis as a copy. Rejected: retrying the Redis delete (still two stores that can disagree); long-lived tokens without sessions (cannot be revoked); an outside sign-in service (too much for this load).
- Codes on their own queue and a provider with a known quota. Rejected: a message broker (a few thousand mails a day do not need one); a full Postgres outbox for codes (people can ask for a new code). A small outbox row is worth it only for the "account deleted" email.
- Jobs one at a time. Rejected: a separate worker process (another thing to deploy); a larger pool (moves the limit, does not remove it).
- Error codes beside messages. Rejected: API versions (one client); generated clients (more tooling than the problem needs).
- Backend owns the session cookie. Rejected: leaving it in Next with the sid hidden (good first step, still two owners).
- Keep two pools, documented as a safeguard. Rejected: adding a replica now; merging the pools, which would let slow reads block writes.
- Order: write the topology section and run jobs in sequence before launch; settle the mailbox limit and move sessions before launch too, while there are no users to migrate; then cookie ownership; error codes last, feature by feature.
- Not changing: the modular single backend, Postgres search, the For You design, the socket hub, the database-locked scheduler. No Kubernetes, broker, search engine or microservices at 1,000 online.

Not checked: nothing was run, so the job lock-up and the session failure come from reading the code. Google's mail limits and the live proxy were not looked up; the mailbox finding stays plausible until they are.

## Order

```mermaid
flowchart LR
  Browser -->|HTTPS| Next[Next.js server]
  Browser -->|/api, /ws| Go[Go server]
  Next -->|session refresh| Go
  Go -->|sync| PG[(PostgreSQL)]
  Go -->|cache, limits, live events| Redis[(Redis)]
  Go -->|files| COS[(Tencent COS)]
  Go -.->|queue| SMTP[Mail server]
  Browser -->|photos| COS
```

1. Before launch: run jobs one at a time, write down the public routes, codes before other mail.
2. Before launch if possible: sessions in PostgreSQL with Redis as a short copy.
3. Later: the backend owns the session cookie, then error codes beside messages.
