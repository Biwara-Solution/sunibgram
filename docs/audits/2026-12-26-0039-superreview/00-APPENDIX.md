# Appendix — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## Disproved

| Finding | Why |
|---|---|
| Y-02 | The load balancer of Tencent sends to all servers when all are unhealthy |
| P-01, P-02 | Measured, no fix worth making. See [01-performance.md](01-performance.md) |
| Redis check without a password never becomes healthy | It does, in the real compose setup |

## Known and deliberate

| Candidate | Recorded in |
|---|---|
| Uploads pass through the app and wait in memory | `shortcut:` in `backend/src/platform/http/mod.rs` |
| Without a formatter for the website | `frontend/CLAUDE.md` |
| Lists with OFFSET | `docs/database.md` |

## Gates

| Gate | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy -D warnings` | pass |
| `cargo test --locked` | 66 and 205 pass |
| `cargo sqlx prepare --check` | pass |
| `npm run check`, `lint`, `test` (42), `build`, `size` | pass |
| Browser tests, in the built image | 19 of 19 pass |
| `cargo audit`, `npm audit` | no known hole. One package without a maintainer: `chrono` |

## Domains not run

17 AI and model integration: the app calls no model.
