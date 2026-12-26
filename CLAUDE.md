# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Sunibgram: university-exclusive social media platform, meant for every campus. For now BINUS University students only (`@binus.ac.id`): the lists are in `backend/src/features/auth/rules.rs` and `frontend/src/lib/features/auth/universities.ts`. Features: posts, replies, reposts, quotes, polls, 24-hour posts, saved posts with folders, follows, communities, events, messages, own feeds, columns, Insights and an admin site. No AI and no paid plan.

- `backend/`: server in Rust (axum, sqlx). It answers `/api` and `/ws` and gives out the website → see [backend/CLAUDE.md](backend/CLAUDE.md)
- `frontend/`: website in Svelte (SvelteKit, built to files) → see [frontend/CLAUDE.md](frontend/CLAUDE.md)
- `Dockerfile`: one image with both. `docker-compose.yml`: Postgres 19, Redis 8 and the app. `docker-compose.override.yml`: added on your own computer, with SeaweedFS for files and Mailpit for emails. The live site uses Tencent COS.

| Read | Before |
|---|---|
| [DESIGN.md](DESIGN.md) | **Any change to a screen, text or scroll list** |
| [docs/system_design.md](docs/system_design.md) | A change to copies, live events, limits or jobs |
| [docs/database.md](docs/database.md) | A new table or query |
| [docs/feed_algorithm.md](docs/feed_algorithm.md) | A change to For you |
| [docs/GOING_LIVE.md](docs/GOING_LIVE.md) | Anything on a server |

## Working Rules

- **UI and text:** use the antislop skills. No pill shapes, no invented numbers, no long dashes.
- **Code:** use ponytail, the smallest change that fully does the task. Reuse what the repo already has.
- **Folders:** one folder for each use case, with the same name in `tests`. Tests check the length of files and the names of folders.
- **Commits:** one commit per finished task, in the existing style (`feat : ...`, `fix : ...`), under the developer's own git name. Never add a Claude author, co-author, link or "Generated with" line.
- **Before a commit:** the checks below for the part that changed.

## Commands

```bash
docker compose up --build                       # everything, http://localhost:8080, emails on http://localhost:8026
docker compose up -d postgres redis files mail  # only what the server needs

cd backend
cargo run                                       # http://localhost:8080, uses backend/.env
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
cargo sqlx prepare -- --all-targets             # after a change of SQL, needs cargo install sqlx-cli

cd frontend
npm run dev                                     # http://localhost:3000, sends /api and /ws to the server
npm run check && npm run lint && npm test && npm run build && npm run size
npm run test:browser                            # clicks through the running app
```

The Rust version is in `backend/rust-toolchain.toml`. Building needs no database: `backend/.sqlx` has the checked queries. Tests need Postgres and an empty Redis (`TEST_REDIS_ADDR`, 127.0.0.1:6399 when empty), and make a new database for each test. GitHub runs all checks for every pull request and every push to `main` and `development`, except for text only (`.github/workflows/checks.yml`). The load test is in `backend/loadtest`.

Demo accounts, when `SEED_DEV=true`: `devin@binus.ac.id`, `bella@binus.ac.id` and `octa@binus.ac.id`, with the password in `SEED_DEV_PASSWORD`.

## Settings

There is no example file. The server reads `backend/.env`, and `backend/.env.docker` in Docker. Never commit either. On Windows write `127.0.0.1`, not `localhost`: Docker listens only there, and the name costs 2 seconds for every connection.

| Names | Use |
|---|---|
| `APP_ENV` | `development` (also when empty) or `production`. It picks the payment key, and production refuses what is only right on your own computer: `SEED_DEV=true`, `SMTP_TLS=off`, `COS_ENDPOINT` and an address without https |
| `DB_HOST`, `DB_PORT`, `DB_USER`, `DB_PASSWORD`, `DB_NAME`, `DB_SSLMODE` | Postgres |
| `DB_MAX_CONNS` | Optional: connections of one server, 40 when empty. All servers together must stay below the limit of Postgres |
| `DATABASE_URL` | Only for tests and `cargo sqlx`: the same database as an address |
| `REDIS_ADDR`, `REDIS_PASSWORD` | Redis |
| `JWT_SECRET`, `OTP_HMAC_SECRET`, `CHAT_MASTER_KEY` | Secrets, the first two 32 characters at least. Messages cannot be read again when `CHAT_MASTER_KEY` changes |
| `JWT_ACCESS_TOKEN_DURATION`, `JWT_SESSION_DURATION` | Optional: how long a token (1 hour) and a login that is not used (7 days) last. Every login ends after 90 days |
| `CODES_PER_DAY` | Optional: codes that the app sends by email in a day, for all people together. 1800 when empty |
| `COS_REGION`, `COS_BUCKET_MEDIA`, `COS_BUCKET_PRIVATE`, `COS_CDN_BASE_URL`, `COS_SECRET_ID`, `COS_SECRET_KEY` | Photos and documents on Tencent COS |
| `COS_ENDPOINT` | Only for development: the address of SeaweedFS. Empty means Tencent |
| `SMTP_HOST`, `SMTP_PORT`, `SMTP_USERNAME`, `SMTP_PASSWORD` | Email |
| `SMTP_FROM` | Optional: the sender, when `SMTP_USERNAME` is not an address |
| `SMTP_TLS` | Only for development: `off` for a mailbox without encryption, such as Mailpit |
| `KLIPY_API_KEY` | Optional: GIFs. Without it the list of GIFs does not load |
| `PAYMENT_API_URL`, `PAYMENT_TEST_API_KEY`, `PAYMENT_LIVE_API_KEY`, `PAYMENT_WEBHOOK_SECRET` | Optional, no feature uses them yet: the payment gateway of Biwara. Development uses the test key and production the live one. The address and the webhook secret are the same for both |
| `ADMIN_EMAIL`, `ADMIN_PASSWORD`, `ADMIN_NAME`, `ADMIN_USERNAME` | The first admin, made at the first start |
| `CORS_ALLOW_ORIGINS`, `TRUSTED_PROXIES` | Address of the site, and of the load balancer in front |
| `HOST`, `PORT`, `WEB_DIR` | Optional: the address and port where the server listens, 8080 when empty, and the folder with the built website (set in the image) |
| `SEED_DEV`, `SEED_DEV_PASSWORD` | Demo data, for development only |

The website has none.

A database from before the rewrite is refused at the start: begin with an empty one.
