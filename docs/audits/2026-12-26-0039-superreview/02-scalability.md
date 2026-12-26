# Scalability — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## S-01 One person can hold any number of live connections, each with its own typing allowance

medium · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `S3:backend/src/platform/live.rs:Live::connect`
- Fix: cap per person, typing counted per person

## S-02 One person can put any number of different reactions on a message

medium · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `S3:backend/src/features/messages/react/mod.rs:react`
- Fix: cap in the insert

## S-03 Going public accepts waiting requests one transaction at a time

medium · M · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `P1:backend/src/features/people/settings/mod.rs:set_private`
- Fix: one transaction

## S-04 Each live event walks through all connected people

low · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `S10:backend/src/platform/live.rs:Live::apply`
- Fix: remove an empty entry where it becomes empty

## S-05 Reactions at the same moment pass the limit of six

low · S · confirmed · defect · pass 2 · **fixed**
- Fingerprint: `R8:backend/src/features/messages/react/mod.rs:count`
- Fix: lock the message, then count
