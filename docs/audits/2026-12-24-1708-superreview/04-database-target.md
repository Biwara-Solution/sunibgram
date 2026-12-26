# Database target — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Basis

Engine: PostgreSQL 16. Only changes that a finding or a workload row asks for are listed. There are no real users yet, so every phase can ship as an ordinary migration.

## Material

Planned volumes for students and posts come from the profile. The others are assumptions. I did not measure current row counts, so "now" is unknown.

- threads · now unknown, 200,000 planned · inserts, plus count, view and score updates · by user, community, parent or newest; `created_at DESC, thread_id DESC`; limit k · hot
- post_seen · now unknown, about 30M · upsert per view, hourly delete · by user and post, and by user for recent days · hot
- likes, bookmarks · now unknown, millions · insert, delete · by user and post, user newest, post newest · hot
- notifications · now unknown, millions · insert · by recipient, newest first, one page · hot
- chats · now unknown, 1M or more · insert, unsend · by room, `chat_id DESC`, limit 40 · hot
- chat_rooms, chat_room_members · now unknown, tens of thousands · join, leave, read position · by user, by room · hot
- users · now unknown, 10,000 · rare updates · by id, username, email, and trigram search · hot
- user_faculties · now unknown, 10,000 · rare updates · by user, joined into lists · hot
- user_relationships · now unknown, up to millions · insert, delete · both directions, newest first · hot
- communities · now unknown, hundreds · rare updates · list, and lookup by `lower(name)` · warm
- community_thread_pins, event_thread_pins · now unknown, hundreds · rare updates · by community or event · warm
- thread_polls, options, votes · now unknown, thousands · vote, change vote · by post, by poll and user · warm
- community_events · now unknown, hundreds · edits, comment count · by community and time · warm
- events · now unknown, hundreds · edits, participant count · by status and time · warm
- reports · now unknown, hundreds · insert, status change · by status, oldest first; count per post for For You · cold
- hashtags, thread_hashtags · now unknown, tens of thousands · upsert per post · by name, by post · warm
- profile_field_changes · now unknown, tens of thousands · insert · by user and field, newest · cold

Target decisions:
- threads: unchanged; add CHECKs as `NOT VALID`, then validate — workload row, Noted D3/D7
- post_seen: B-tree on `seen_at` or daily partitions, once measured — finding "The hourly delete of old `post_seen` rows"
- likes, bookmarks, user_relationships: unchanged — workload rows
- notifications: add a retention period — Noted D20
- chats, chat_media: erase content, rows and files on unsend — finding "An unsent message keeps its content"
- chat_rooms, chat_room_members: schema unchanged; change the count in one transaction — finding "Leaving a group chat"
- users: unique index on `lower(user_name)`, and a CHECK on the name length — findings "Usernames are unique by exact case" and "Names over 50 characters"
- user_faculties: `PRIMARY KEY (user_id)` — finding "One faculty per student"
- communities: unique index on `lower(name)`; drop the visibility index — finding "Community names", Noted D4
- community_thread_pins, event_thread_pins: `PRIMARY KEY (community_id)` and `PRIMARY KEY (event_id)` — finding "One faculty per student"
- thread_polls, options, votes: tables unchanged, lock the vote in code; drop the `ends_at` index — finding "Two quick changes of a poll vote", Noted D4
- community_events: foreign key on `pinned_comment_id`, a time CHECK, drop three indexes — finding "Editing a community event", Noted D3/D7 and D4
- events: status, type and time CHECKs — Noted D3/D7
- event_action_confirmations: `event_title varchar(255)` — Noted D3
- reports: `reporter_id` nullable with `ON DELETE SET NULL`, and two partial unique indexes — findings "Deleting an account also deletes the reports" and "One open report"
- hashtags, thread_hashtags: unchanged; write them with the post — finding "A post is committed before its hashtags"
- profile_field_changes: columns fit once names stop at 50 — finding "Names over 50 characters"

Not checked: I ran no test, migration or database query, so the concurrency findings come from reading the code. I did not read the end of `backend/infrastructure/repository/trending_thread/trending_thread_repository.go` (after about line 207). That GORM's `Save` writes every column is from memory, not from its documentation.

## Order

1. **Expand.** Remove doubles, add unique indexes on `lower(user_name)` and `lower(name)`, one-row keys for faculties and pins, partial unique indexes for open reports. Verify: the migration runs twice on a filled test database. Back: drop the indexes.
2. **Clean.** Empty the content of messages that were already unsent. This cannot be undone, and it is what the Privacy page promises.
3. **Settle by measuring.** `post_seen` cleanup under load, then a B-tree or partitions.
