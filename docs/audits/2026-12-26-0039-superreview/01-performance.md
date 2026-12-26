# Performance — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## P-01 My faculty lacks the two query fixes of its neighbours

medium · S · plausible · debt · pass 1 · **disproved**
- Fingerprint: `P2:backend/src/features/posts/filter.rs:Filter::write faculty`
- Fix: EXISTS with OFFSET 0, after EXPLAIN
- Now: Measured on 10,000 students and 200,000 posts: 1576 against 1588 pages read, 10 against 6 ms. No gain.

## P-02 A search for one or two letters can read every post

low · S · plausible · debt · pass 1 · **disproved**
- Fingerprint: `P2:backend/src/features/posts/filter.rs:Filter::write words`
- Fix: whole words, after EXPLAIN
- Now: Measured on the same data: a search for `zq` took 0.4 to 0.6 s and whole words 0.05 s, but then part of a word finds nothing, which a test expects. Too rare to change what a search finds.

## P-03 The list of own feeds reads the whole table

low · S · plausible · debt · pass 1 · **fixed**
- Fingerprint: `P13:backend/src/features/feeds/feed.rs:open`
- Fix: by id list, after EXPLAIN
