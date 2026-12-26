# Access — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## T-01 The hidden-post answer tells outsiders who posts in a private community

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `T1:backend/src/features/posts/visible.rs:why_hidden`
- Fix: answer only the community or only the person, by reason

## T-02 A banned or removed member can put new text into the community by editing

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `T2:backend/src/features/posts/edit_post/mod.rs:edit`
- Fix: membership check on edit

## T-03 A blocked person can page through followers of the blocker

low · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `T2:backend/src/features/people/list_followers/mod.rs:people_around`
- Fix: may_see

## Noted, lower value

- A member who left a public community can still edit an old post there. Someone who is banned cannot.
