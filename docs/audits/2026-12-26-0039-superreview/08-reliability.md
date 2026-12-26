# Reliability — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## R-01 An error after the commit makes send again send a message twice

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `R4:backend/src/features/messages/send_message/mod.rs:send`
- Fix: never fail after the commit

## R-03 Blocking is separate steps, and a follow can survive a block

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `R10:backend/src/features/people/block/mod.rs:block`
- Fix: one transaction, check again in connect

## R-04 Removing a reported post is two transactions

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `R10:backend/src/features/reports/answer_report/mod.rs:remove_post`
- Fix: one transaction

## R-05 Renewing the session has no time limit

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `R2:frontend/src/lib/platform/session/refreshClient.ts:refresh`
- Fix: 15 seconds

## R-07 A like and an unlike at the same moment lock each other and one gets an error

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `R10:backend/src/features/posts/like/mod.rs:unlike`
- Fix: lock the post first in unlike, unsave, unrepost and delete

## R-02 Six creating routes are not behind once

medium · M · confirmed · drift · pass 1 · **fixed**
- Fingerprint: `R4:backend/src/features/messages/mod.rs:routes`
- Fix: add the layer and send the key

## R-06 Saved changes answer with an error when the clean-up fails

low · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `R5:backend/src/features/communities/update_community/mod.rs:update`
- Fix: log and go on

## R-08 Removing a reported post while its author deletes it can lock both

low · S · confirmed · defect · pass 2 · **fixed**
- Fingerprint: `R10:backend/src/features/reports/answer_report/mod.rs:remove_post lock`
- Fix: lock the post before its reports

## Noted, lower value

- `auth/delete_account` and `leaving.rs` lock the leaving person before the others, a follow locks in order of number. At the same moment one can fail. The job tries again, an admin presses again.
- `people/settings` going public: a request that arrives while it waits is locked out of order. Needs three changes at one moment.
- `posts/edit_post` asks for the ban before the upload, not again at the save.
