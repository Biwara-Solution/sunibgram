# Structure — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## A-01 Any student can change their own faculty through the API

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `A9:backend/src/features/people/edit_profile/mod.rs:faculty_id`
- Fix: remove the field

## A-02 Four message files of 20 MB pass the app and are refused above 25 MB

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `A3:backend/src/platform/http/layers.rs:MOST_UPLOAD`
- Fix: the app checks the sum

## A-03 Four server limits have no words, so the app says try again

low · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `A9:frontend/src/lib/platform/errors/errorText.ts:TEXTS`
- Fix: four texts

## A-05 The time parser of events is written twice

low · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `A3:backend/src/features/events/form.rs:read_time`
- Fix: one function in platform/text.rs

## A-04 Server code that no client uses

low · M · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `A7:backend/src/features/collections/mod.rs:show_collection::one`
- Fix: delete it; the banner column needs a decision
- Now: The banner of a profile is gone too, with migration 0004.
