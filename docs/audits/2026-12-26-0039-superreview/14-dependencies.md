# Dependencies — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## B-01 The check of SQL against real tables never runs

medium · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `B5:backend/.cargo/config.toml:SQLX_OFFLINE`
- Fix: prepare --check in CI

## B-02 The weekly check is not on the default branch

medium · S · plausible · defect · pass 1 · **fixed**
- Fingerprint: `B4:.github/workflows/checks.yml:schedule`
- Fix: owner merges to main; line in the guide

## B-04 No formatter for the website and no record of it

low · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `B6:frontend/package.json:scripts`
- Fix: write the choice down

## B-05 ESLint is configured through a deprecated function

low · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `B7:frontend/eslint.config.js:ts.config`
- Fix: defineConfig

## B-03 Every push builds everything, also for text only

low · M · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `B8:.github/workflows/checks.yml:browser`
- Fix: paths-ignore, no double run

## Noted, lower value

- `cargo audit`: `chrono` is unmaintained (RUSTSEC-2026-0543). No upgrade exists, and no known hole.
- The base images in `Dockerfile` have no fixed version.
