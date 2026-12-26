# Tests and guards — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## G-01 The race test never sends an unlike or unsave

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `G6:backend/tests/platform/cache/mod.rs:after_many_changes_at_once_every_copy_equals_the_database`
- Fix: right addresses, no dropped answers

## G-02 The deletion test passes when a counter is forgotten

medium · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `G2:backend/tests/auth/delete_account/mod.rs:a_due_account_goes_with_everything_of_it_and_the_counts_of_others_go_down`
- Fix: DRIFT after deletion, catalogue test

## G-03 Nothing checks ON DELETE and the index of a link

medium · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `G1:backend/tests/database/schema/mod.rs:every_table_says_what_it_is`
- Fix: a test over pg_constraint

## G-05 Removing the place from a photo has no test

medium · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `G4:frontend/src/lib/platform/photos/compressImage.ts:compressImage`
- Fix: browser test with Exif

## G-04 The live chat logic has no unit test

medium · M · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `G4:frontend/src/lib/features/messages/chatCache.ts:tests`
- Fix: chatCache.test.ts

## G-06 Deleting a group and refusals have no test

low · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `G4:backend/src/features/messages/delete_group/mod.rs:delete_group`
- Fix: tests

## G-07 CLAUDE.md promises a folder check that the backend does not have

low · S · confirmed · drift · pass 1 · **fixed**
- Fingerprint: `G1:backend/tests/structure/mod.rs:folders`
- Fix: correct the sentence

## G-08 Two tables with the same counter name hide each other in the check

low · S · confirmed · debt · pass 2 · **fixed**
- Fingerprint: `G2:backend/tests/database/schema/mod.rs:DRIFT.contains`
- Fix: compare table and column

## G-09 The race test never unfollows

low · S · confirmed · debt · pass 2 · **fixed**
- Fingerprint: `G6:backend/tests/platform/cache/mod.rs:unfollow`
- Fix: add it

## G-10 The GIF test looks for an admin, whom search never shows, and passes only by speed

low · S · confirmed · defect · pass 3 · **fixed**
- Fingerprint: `G6:frontend/tests/browser/gif/gif.spec.ts:octa`
- Fix: look for a student
