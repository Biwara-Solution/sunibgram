# Dependencies — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Summary

11 findings after merging doubles: 2 critical, 3 medium, 6 low.

## Findings

### B-01 — One signed-in request can exhaust server memory through Fiber 2.52.6's form decoder

- **Severity:** critical · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `B2:backend/go.mod:github.com/gofiber/fiber/v2`
- **Checked live:** sent to the test server: one request of 22 bytes, container killed for memory (exit 137).
- Anchor: `github.com/gofiber/fiber/v2` in `backend/go.mod`; reached by `ThreadController.MarkSeen`, `POST /api/threads/seen`
- Evidence: `backend/go.mod:10`; `backend/webapi/controller/thread/thread_controller.go:149`; `backend/webapi/router/thread/thread_routes.go:32`; `backend/domain/model/thread/feed.go:22-26`. Module cache `gofiber/fiber/v2@v2.52.6`: `internal/schema/cache.go:77-84`, `internal/schema/decoder.go:234-241`, `ctx.go:397-416`.
- Cost: `BodyParser` accepts form bodies as well as JSON. A key such as `Posts.&lt;huge number&gt;.ID` becomes a slice index, and `reflect.MakeSlice(t, idx+1, idx+1)` allocates it with no limit. The `len(req.Posts) &gt; 50` check runs after the allocation. A Go out-of-memory error is fatal, so `recover.New()` cannot catch it. Everyone loses the API and the live connection. The unbounded allocation was read in source. The process kill is inferred from Go and Linux defaults, not run.
- Complexity: memory O(index the sender types) → O(16,000) at most, the default in `gofiber/schema@v1.8.8/decoder.go:23`, or O(50) with a JSON-only parse
- Fix: upgrade Fiber to a patched v2 release (from memory 2.52.9 or later; check the advisory). Until then, refuse anything but JSON on `/threads/seen`. It is the only `BodyParser` target found with a slice of structs. Also for `/security-review`.
- Guard: a test that posts `Posts.100000000.ID=1` as a form and expects 400 without a large allocation

### B-02 — A small crafted WebP passes the 25-million-pixel limit and decodes to about 1 GiB

- **Severity:** critical · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `B2:backend/go.mod:golang.org/x/image`
- **Checked live:** sent to the test server: a file of 54 bytes, container killed for memory.
- Anchor: `golang.org/x/image` in `backend/go.mod`; reached by `smallCopies`
- Evidence: `backend/go.mod:16`; `backend/application/usecase/storage/small_copies.go:35-38`, `:57-58`, `:67`; `backend/application/usecase/storage/storage_service.go:64`. Module cache `golang.org/x/image@v0.36.0/webp/decode.go:105-114`, `:137-149`.
- Cost: `DecodeConfig` returns the size in the outer VP8X header. `Decode` then uses the size in the inner VP8L chunk and never compares them. An outer 1000×1000 with an inner 16384×16384 passes `maxPixels` and allocates 16384 × 16384 × 4 bytes. Four run at once, so about 4 GiB. Version 0.36.0 also lacks the later limit on Huffman groups; the comment in v0.47.0 `vp8l/decode.go` puts that at over 3 GiB from a 12 MiB file. Read in source, not run.
- Complexity: memory O(inner pixels, up to 268 million) → O(`maxPixels`, 25 million)
- Fix: upgrade `golang.org/x/image`. v0.47.0, already in the local module cache, has both checks in `webp/decode.go` and `vp8l/decode.go`. Check its required Go version together with the next finding. Also for `/security-review`.
- Guard: a `small_copies_test.go` case with mismatched VP8X and VP8L sizes that expects no copies

### B-03 — The backend is pinned to Go 1.24, which no longer gets security fixes

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `B5:backend/go.mod:go`
- Anchor: `go` directive in `backend/go.mod`; builder image in `backend/Dockerfile`
- Evidence: `backend/go.mod:3`; `backend/Dockerfile:1`. The module cache holds toolchains `go1.24.0`, `go1.26.12` and `go1.27.5`.
- Cost: Go supports its two newest majors (policy from memory). With 1.27 released, fixes to `net/http`, `crypto/tls` and image decoding no longer reach this server. Builds also differ: the local Go 1.23.5 selects exactly 1.24.0 from February 2025, while Docker takes the last 1.24 patch. Local tests therefore run on an older standard library than the image.
- Fix: move the `go` directive and the builder image to the same supported version, with a full patch number in both
- Guard: a check that the `go.mod` version equals the Dockerfile tag

### B-04 — Nothing checks dependencies for known vulnerabilities

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `B4:claude.md:the pre-commit rule in `CLAUDE.md`; `.github/workflows/`
- Anchor: the pre-commit rule in `CLAUDE.md`; `.github/workflows/`
- Evidence: `CLAUDE.md:21`; `.github/workflows/deploy.yml:4-5`; `frontend/package.json:5-11`. `.github` holds only `workflows`, with no update-bot configuration.
- Cost: the first two findings are both already fixed upstream, and nothing reported them. `next` is locked at 16.2.6, and its later fixes would be missed the same way.
- Fix: add `govulncheck ./...` and `npm audit --omit=dev` to the pre-launch steps, and enable Dependabot alerts on the repository
- Guard: the same two commands on a schedule

### B-05 — The frontend runs on Node 20 in Docker and Node 24 locally, and nothing pins either

- **Severity:** medium · **Effort:** S · **Confidence:** plausible · **Kind:** debt · **Status:** new
- **Fingerprint:** `B5:frontend/package.json:the three `FROM node:20` stages in `frontend/Dockerfile`
- Anchor: the three `FROM node:20` stages in `frontend/Dockerfile`
- Evidence: `frontend/Dockerfile:1`, `:7`, `:27`; `frontend/package.json:1-39` (no `engines`). `node -v` on this computer prints v24.22.3.
- Cost: the build is checked on one major and shipped on another. Node 20 reached end of life in April 2026 (from memory), so the public web server would launch on a runtime without security fixes.
- Fix: use one supported LTS major in all three stages, `engines.node` and `@types/node`
- Guard: `engines` plus `engine-strict=true` in `.npmrc`
- Settle: confirm the Node 20 end-of-life date on the Node.js release schedule

### B-06 — Alpine 3.21 is past its support period

- **Severity:** low · **Effort:** S · **Confidence:** plausible · **Kind:** debt · **Status:** new
- **Fingerprint:** `B5:-:runtime stage of `backend/Dockerfile`
- Anchor: runtime stage of `backend/Dockerfile`
- Evidence: `backend/Dockerfile:12-14`
- Cost: `ca-certificates`, `tzdata` and the base packages stop getting updates. The Go binary is static, so exposure is small.
- Fix: move to a supported Alpine release when the Go image changes
- Guard: Dependabot's `docker` ecosystem
- Settle: confirm the 3.21 end-of-support date (November 2026, from memory) on the Alpine releases page
- **Also seen by:** infrastructure.

### B-07 — Development uses Turbopack and production uses webpack, with no reason recorded

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `B2:frontend/package.json:scripts.build`
- Anchor: `scripts.build` in `frontend/package.json`
- Evidence: `frontend/package.json:6`, `:8`; `frontend/next.config.ts:3-27` (no webpack settings); `frontend/node_modules/next/dist/docs/01-app/02-guides/upgrading/version-16.md:142-160`
- Cost: `--webpack` opts out of the Next 16 default. Bundler differences, such as CSS order, appear only in the production build. The flag came in commit `e9dbe17`, "fix deploy", so nobody can tell when it may go.
- Fix: try `next build` without the flag. If it fails, record why and when to remove it.
- Guard: none needed once both use one bundler

### B-08 — Neither part has an enforced formatter, and committed Go files are already unformatted

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `B6:claude.md:the pre-commit rule in `CLAUDE.md`
- Anchor: the pre-commit rule in `CLAUDE.md`
- Evidence: `CLAUDE.md:21`; `frontend/package.json:5-11`; `frontend/eslint.config.mjs:5-16`. With line endings normalised, `gofmt -l` names `backend/domain/model/user/user.go`, `backend/domain/model/user_profile/user_profile.go`, `backend/domain/model/community_event/community_event.go` and `backend/application/usecase/user/user_service.go`.
- Cost: an editor that formats on save adds unrelated changes to a commit. With `core.autocrlf=true` and no `.gitattributes`, `gofmt -l` on Windows also lists correctly formatted files, so it cannot serve as a check.
- Fix: add `.gitattributes` with `* text=auto eol=lf`, run `gofmt -w` once, and add `gofmt -l` to the rule. Choose a frontend formatter or record that there is none.
- Guard: `gofmt -l` must print nothing

### B-09 — A separate Helmet module duplicates the one inside Fiber

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `B1:backend/go.mod:github.com/gofiber/helmet/v2`
- Anchor: `github.com/gofiber/helmet/v2` in `backend/go.mod`; `NewServer`
- Evidence: `backend/go.mod:11`; `backend/cmd/bootstrap/server.go:37-45`. Module cache `gofiber/fiber/v2@v2.52.6/middleware/helmet/config.go:8-81`.
- Cost: security headers depend on a second module that must be updated separately. Its `go.mod` targets Fiber 2.44.
- Fix: import `github.com/gofiber/fiber/v2/middleware/helmet` and drop the module. All seven fields used exist there with the same names and types.
- Guard: a test that asserts the response headers

### B-10 — The ESLint preset is two patches behind Next.js

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `B2:frontend/package.json:eslint-config-next`
- Anchor: `eslint-config-next` in `frontend/package.json`
- Evidence: `frontend/package.json:18`, `:35`
- Cost: the preset is pinned exactly while `next` floats, so each update widens the gap and lint rules describe an older version
- Fix: set both to the same exact version and update them together
- Guard: a Dependabot group for `next` and `eslint-config-next`

### B-11 — Workflow actions that can reach the deploy role are pinned by movable tags

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** debt · **Status:** new
- **Fingerprint:** `B4:.github/workflows/deploy.yml:uses:`
- Anchor: `uses:` lines in `.github/workflows/deploy.yml`
- Evidence: `.github/workflows/deploy.yml:19-21`, `:31`, `:52-61`, `:114`
- Cost: `id-token: write` covers every job, including the one that runs third-party `dorny/paths-filter@v3`. A moved tag could request the AWS deploy role. The workflow now runs only by hand, which limits this.
- Fix: when the workflow is rewritten for the new server, pin actions by commit SHA and grant `id-token` only to jobs that need it
- Guard: Dependabot's `github-actions` ecosystem

## Noted, lower value

- `frontend/components/ui/avatar.tsx:3`: `@radix-ui/react-avatar` serves one component, imported only by `frontend/components/shared/Avatar.tsx:2`.
- `frontend/lib/utils.ts:1-6`: `clsx` and `tailwind-merge` serve four `cn()` calls, three of them in `ui/avatar.tsx`. The fourth, `frontend/components/post/PostParts.tsx:95`, has no Tailwind classes to merge.
- `frontend/package.json:7`: the `tino` script uses POSIX syntax, which npm's default Windows shell cannot run.
- `frontend/app/layout.tsx:2`: `next/font/google` makes the image build depend on Google Fonts being reachable.
- `docker-compose.yml:3`, `:22`: `postgres:16-alpine` and `redis:7-alpine` float within a major. Acceptable for local use.
- `.claude/scheduled_tasks.lock`, `.claude/settings.local.json` and `.DS_Store` are tracked in a public repository.
- `backend/go.mod:37`: pgx 5.6.0 predates the SQL injection fix in 5.9.2. Not reachable as configured: it needs the simple protocol, which `backend/infrastructure/config/db.go:65-69` does not enable.

## Probed and clean

- B1: every direct Go module and npm runtime package has an import or a configuration use. No two libraries for dates, HTTP, validation, state or icons.
- B2: Next 16, React 19, TanStack Query v5, Fiber v2, PostgreSQL 16 and Redis 7 match the records. No npm `overrides`, no Go `replace`.
- B3: one lockfile per part, both tracked. `package-lock.json` root ranges equal `package.json`, and installed versions of direct packages equal the lock. `go.sum` was not verified against `go.mod`.
- B4: every npm package resolves to the npm registry with an integrity hash. Install scripts exist only in `sharp` and `unrs-resolver` (dev). No `curl | sh` or `@latest` in the Dockerfiles.
- B7: searches for deprecated Zod string formats, removed Next.js APIs and common deprecated Go and Redis calls found no confirmed use. This was a pattern search, not a full check.

## Not applicable

- B5, generators: the repository has no code generator.
- B8: no pipeline runs on push, and `deploy.yml` already has build caches, path filters and parallel builds. The missing CI gate belongs to Tests and guards.
