# Operability — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## O-01 /health says email is up while every code email fails

high · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `O8:backend/src/app/health.rs:health`
- Fix: Note failing since when in Redis; late after 5 minutes; also catches a refused BLPOP

## O-02 Nothing tells the owner when the app answers with errors

medium · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `O11:backend/src/app/health.rs:log_numbers`
- Fix: errors in /health

## O-03 Files of deleted accounts can stay for ever and the job counts as done

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `O8:backend/src/platform/files.rs:delete_waiting`
- Fix: fail when a row is older than a day

## O-06 The copy of someone's data leaves out nine tables

medium · S · confirmed · defect · pass 2 · **fixed**
- Fingerprint: `O7:backend/src/features/auth/export_account/mod.rs:PARTS`
- Fix: add them, and a test that every table about a person is in the copy or in a list with the reason

## O-04 What an admin did is only in a rotating log

medium · M · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `O3:backend/src/platform/http/layers.rs:admins_only`
- Fix: table admin_actions

## O-05 The promised copy of data cannot be made without writing code

medium · M · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `O7:docs/GOING_LIVE.md:copy-of-their-data`
- Fix: an export command

## Noted, lower value

- `/health` says `late` for email until the next email is sent, also when only one address refused it.
- `/health` says `many` only from 100 requests in five minutes on.
