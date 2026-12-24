# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Sunibgram — university-exclusive social media platform. Binus University students only (`@binus.ac.id`). Features: posts, replies, reposts, quotes, polls, 24-hour posts, saved posts with folders, follows, communities, events, messages, own feeds, columns, Insights and an admin site. No AI and no paid plan.

**Monorepo:**
- `backend/`: Go/Fiber REST API (port 8080) → see [backend/CLAUDE.md](backend/CLAUDE.md)
- `frontend/`: Next.js app (port 3000) → see [frontend/CLAUDE.md](frontend/CLAUDE.md)
- `docker-compose.yml`: Postgres 16, Redis 7, app container. Photos and documents are in Tencent COS, not in a container. Going live: [docs/GOING_LIVE.md](docs/GOING_LIVE.md).

**Any change to a screen, text or scroll list must follow [DESIGN.md](DESIGN.md).** Read it first.

## Working Rules

- **UI and text:** use the antislop skills. No pill shapes, no invented numbers, no long dashes.
- **Code:** use ponytail, the smallest change that fully does the task. Reuse what the repo already has.
- **Commits:** one commit per finished task, in the existing style (`feat : ...`, `fix : ...`), under the developer's own git name. Never add a Claude author, co-author, link or "Generated with" line.
- **Before a commit:** `go vet` and `go test` for backend changes; type check and lint for frontend changes.

---

## Dev Commands

**Infrastructure only:**
```bash
docker compose up postgres redis -d
```

**Backend locally:**
```bash
cd backend && go run ./cmd/main.go   # uses backend/.env
```

**Full stack via Docker:**
```bash
docker compose up --build            # uses backend/.env.docker
```

**Frontend:**
```bash
cd frontend
npm run dev      # dev server
npm run build    # production build
npm run lint     # eslint
npm test         # small helpers
npm run size     # after a build: fails when a page loads too much code
```

**Build backend binary:**
```bash
cd backend && go build -o server ./cmd/main.go
```

**Backend lint/vet:**
```bash
cd backend && go vet ./...
```

**Backend tests:**
```bash
cd backend && go test ./...
```

---

**Tests that need a database** are skipped without it. Use an empty database and a separate Redis, because the tests clear both. A Redis that holds other data is refused, and two runs on the same database wait for each other:
```bash
TEST_DATABASE_URL=postgres://... TEST_REDIS_ADDR=127.0.0.1:... go test -p 1 ./...
```
GitHub runs all checks for every push (`.github/workflows/checks.yml`).

`./...` skips folders whose name starts with `_`, so a test for `_shared` code lives next to it in the parent folder (`webapi/controller/errors_test.go`).

---

## Environment Setup

There is no example file. The backend reads `backend/.env` (`backend/.env.docker` in Docker). Never commit either.

| Names | Use |
|---|---|
| `DB_HOST`, `DB_PORT`, `DB_USER`, `DB_PASSWORD`, `DB_NAME`, `DB_SSLMODE` | Postgres |
| `DB_MAX_CONNS` | Optional: connections of one server. All servers together must stay below the limit of Postgres |
| `REDIS_ADDR`, `REDIS_PASSWORD` | Redis |
| `JWT_SECRET`, `OTP_HMAC_SECRET`, `CHAT_MASTER_KEY` | Secrets. Messages cannot be read again when `CHAT_MASTER_KEY` changes |
| `JWT_ACCESS_TOKEN_DURATION`, `JWT_SESSION_DURATION` | Optional: how long a token (1 hour) and a login that is not used (7 days) last. Every login ends after 90 days |
| `CODES_PER_DAY` | Optional: codes that the app sends by email in a day, for all people together. 1800 when empty |
| `COS_REGION`, `COS_BUCKET_MEDIA`, `COS_BUCKET_PRIVATE`, `COS_CDN_BASE_URL`, `COS_SECRET_ID`, `COS_SECRET_KEY` | Photos and documents on Tencent COS |
| `POSTGRES_SHARED_BUFFERS` | Read by `docker-compose.yml`, not by the backend. 512MB when empty |
| `SMTP_HOST`, `SMTP_PORT`, `SMTP_USERNAME`, `SMTP_PASSWORD` | Email |
| `ADMIN_EMAIL`, `ADMIN_PASSWORD`, `ADMIN_NAME`, `ADMIN_USERNAME` | The first admin, made at the first start |
| `CORS_ALLOW_ORIGINS`, `TRUSTED_PROXIES` | Address of the site, and of the load balancer in front |
| `SEED_DEV`, `SEED_DEV_PASSWORD` | Demo data, for development only |

The frontend needs `frontend/.env.local`:
```env
NEXT_PUBLIC_API_URL=http://localhost:8080
NEXT_PUBLIC_SOCKET_URL=http://localhost:8080
API_URL=http://localhost:8080
NEXT_PUBLIC_KLIPY_API_KEY=<optional, for GIFs>
```

A database from before the redesign is refused at the start: begin with an empty one.

---

## Architecture Summary

**Backend**: strict clean architecture, Go module `github.com/sunibgram`. See [backend/CLAUDE.md](backend/CLAUDE.md) for layer rules, patterns and adding new features.

**Frontend**: Next.js App Router, TypeScript strict, TanStack Query v5 (server state), Zustand (client state), React Hook Form + Zod, own components and icons. See [frontend/CLAUDE.md](frontend/CLAUDE.md).
