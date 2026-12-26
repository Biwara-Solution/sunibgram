# Infrastructure — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Summary

6 findings after merging doubles: 1 high, 3 medium, 2 low.

## Findings

### I-01 — No service in `docker-compose.yml` has a restart policy or resource limits

- **Severity:** high · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `I1:docker-compose.yml:services.postgres`
- Anchor: `services.postgres`, `services.redis`, `services.app`
- Evidence: docker-compose.yml:2-19, docker-compose.yml:21-34, docker-compose.yml:36-65, backend/infrastructure/config/db.go:69-73, backend/cmd/main.go:29-31, docs/GOING_LIVE.md:5, docs/GOING_LIVE.md:21
- Cost: GOING_LIVE.md tells the owner to use this file's settings on the server. Its "own computer only" note covers just the password and ports. Scenario: the server reboots at night, or the backend panics because Postgres is unreachable at start. The container stays down until somebody logs in. With no memory limits, one spike in the app can make the kernel kill Postgres on the same host.

| Service | Has | Lacks |
|---|---|---|
| `postgres` | healthcheck | restart, memory limit, `stop_grace_period` |
| `redis` | healthcheck, `maxmemory` | restart, container limit |
| `app` | healthcheck, healthy dependencies, 40 s grace | restart, memory limit |

- Fix: add `restart: unless-stopped` to all three, `mem_limit` per service, and a longer `stop_grace_period` for Postgres. If production will not use compose, say so in GOING_LIVE.md and put these settings where it does run.
- Guard: a CI step that reads `docker compose config` and fails when a service has no `restart`.

### I-02 — The frontend image drops `API_URL` at runtime but bakes it into the `/api` rewrite

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `I11:frontend/next.config.ts:frontend/Dockerfile `runner` stage`
- Anchor: frontend/Dockerfile `runner` stage
- Evidence: frontend/Dockerfile:13-14, frontend/Dockerfile:27-33, frontend/next.config.ts:19-25, frontend/app/auth/refresh/route.ts:35-50, .github/workflows/deploy.yml:100, docs/GOING_LIVE.md:25
- Cost: there are two consumers and each needs the value at a different time.
  - The rewrite is fixed at build. Next writes it to `routes-manifest.json` and reads it at start (`filesystem.js:204,210`). Changing `API_URL` on the server does nothing, though GOING_LIVE.md says only the other three are fixed.
  - `/auth/refresh` reads it at runtime, where the image does not set it. It then falls back to `NEXT_PUBLIC_API_URL`. Scenario: with the Dockerfile default, that is `localhost:8080` inside the web container. Every renewal answers 503, so a page reload cannot restore the session. With a public address, it works only if the container can reach its own public address.
- Fix: repeat `ARG API_URL` and `ENV API_URL` in the `runner` stage. Say in GOING_LIVE.md that `API_URL` is needed at build and at runtime, with the same value.
- Guard: a smoke test of the built image that calls `/auth/refresh` with a fake `sid` and expects `revoked`, not 503.

### I-03 — The backend has no `.dockerignore`, so both secret files enter the builder layer

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `I8:backend/.gitignore:backend/Dockerfile `COPY . .`
- Anchor: backend/Dockerfile `COPY . .`
- Evidence: backend/Dockerfile:8, backend/Dockerfile:18, backend/.gitignore:1-5, docker-compose.yml:37-39. `backend/.env`, `backend/.env.docker` and a 332 MB `backend/.gocache` are on disk; contents were not opened.
- Cost: the final image is clean, because it copies only the binary. But `docker compose up --build` stores the database, JWT, chat and COS secrets in the local build cache. Scenario: someone pushes the `builder` target or exports the cache with `mode=max` from a working copy, and the secrets leave the computer. Each build also sends 332 MB of cache, and changes there force a recompile.
- Fix: add `backend/.dockerignore` with `.env*`, `.gocache`, `.gotmp`, `server`, `*.md`.
- Guard: a CI check that each folder with a Dockerfile has a `.dockerignore` listing `.env*`.

### I-04 — GOING_LIVE.md asks for a root `.env`, which git does not ignore in a public repository

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `I8:docs/going_live.md:root `.gitignore`
- Anchor: root `.gitignore`
- Evidence: .gitignore:1, docs/GOING_LIVE.md:3, docs/GOING_LIVE.md:21, docker-compose.yml:6. `git check-ignore .env` matches nothing.
- Cost: today that file holds only `POSTGRES_SHARED_BUFFERS`. It is also where compose reads any value that replaces the literal `postgres` password. Scenario: the owner adds the live password there, runs `git add .`, and it is public permanently.
- Fix: add `.env*` to the root `.gitignore`.
- Guard: GitHub secret scanning with push protection.

### I-05 — The backend container runs as root

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `I9:-:backend/Dockerfile final stage`
- Anchor: backend/Dockerfile final stage
- Evidence: backend/Dockerfile:12-22; the frontend does this correctly at frontend/Dockerfile:35-42
- Cost: there is no writable mount, which limits the damage. Scenario: a hole in upload or image parsing gives an attacker root inside the container, with a package manager and shell available.
- Fix: add `USER nobody` before `CMD`. Port 8080 needs no privilege.
- Guard: a CI check that the last stage of each Dockerfile has a `USER`.

### I-06 — The frontend runtime uses the full Node image

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `I9:-:frontend/Dockerfile `runner` stage`
- Anchor: frontend/Dockerfile `runner` stage
- Evidence: frontend/Dockerfile:27, frontend/Dockerfile:38-46
- Cost: the runtime needs only `node server.js`, but ships the full Debian image with its build tools. Every deploy pulls the larger image, and a scanner reports holes in packages the app never uses.
- Fix: `FROM node:&lt;supported&gt;-slim AS runner`. The `groupadd` and `useradd` lines keep working on Debian slim.
- Guard: none worth adding.

## Noted, lower value

- I6: `container_name` and fixed host ports stop a second `app` copy under compose: docker-compose.yml:40, docker-compose.yml:43-44.
- I7: fixed-data seeding ignores database errors, so the app can start without roles or an admin: backend/infrastructure/migration/migrate.go:113-128, backend/infrastructure/seeder/admin_seeder.go:67-70.
- I11: a mistyped `TRUSTED_PROXIES` entry is dropped silently, as is a bad `DB_MAX_CONNS`: backend/webapi/middleware/client_ip.go:14-21, backend/infrastructure/config/db.go:32-35.
- I11: `NEXT_PUBLIC_APP_URL` has no build argument, so setting it for Docker does nothing. Links fall back to the page address: frontend/Dockerfile:16-22, frontend/lib/shareUrl.ts:2-5.
- I11: the backend is `app` in one default and `backend` in another: frontend/Dockerfile:13, .github/workflows/deploy.yml:100.
- I10: when `deploy.yml` is repointed, pin actions to commit hashes. They run with `id-token: write` for the whole workflow: .github/workflows/deploy.yml:19-21, .github/workflows/deploy.yml:31.
- I7: the `changes` job has no effect while the only trigger is manual: .github/workflows/deploy.yml:24-42.
- I8: `.claude/settings.local.json`, `.claude/scheduled_tasks.lock` and `.DS_Store` are tracked. A keyword search of the settings file found no secret-like entries.

## Probed and clean

- I1, partly: the app waits for healthy Postgres and Redis, and has a 40 s grace period: docker-compose.yml:48-59.
- I2, backend side: body limits, upload deadline, compression and proxy address handling were read in `uploads.go`, `client_ip.go` and `server.go`. Socket pings every 25 s.
- I5, Postgres: data is on a volume, `shared_buffers` is configurable, and 40 connections fit under the default 100.
- I6, code side: jobs take a database lock (scheduler.go:156-173), live events cross servers through Redis (hub.go:99-105), and no backend write to local disk turned up in a search.
- I7, migrations: they finish before the server listens, hold one lock across servers, run each file in a transaction, and refuse an old database: migrate.go:32-111.
- I8: no real env file is tracked now. Database errors hide the password: db.go:38-43. The KLIPY key is public by design.
- I9: both images are multi-stage, and the frontend runs as its own user.
- I10: no `:latest` tag and no auto-updater.

## Not applicable

- I3: there is no separate realtime server. The hub is application code, which belongs to Events E5.
- I4: there is no change-data capture or connector.
