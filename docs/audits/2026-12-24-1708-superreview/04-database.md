# Database — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Summary

9 findings after merging doubles: 2 high, 6 medium, 1 low.

## Findings

### D-01 — An unsent message keeps its content in the database and its files in storage

- **Severity:** high · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `D1:backend/application/usecase/chat/chat_service.go:backend/infrastructure/repository/chat/chat_repository.go:71-76`
- **Checked live:** reproduced: text, row and file all stay.
- **Anchor:** `backend/infrastructure/repository/chat/chat_repository.go:71-76`
- **Evidence:**
  - `SoftDelete` sets only `deleted_at`. `backend/application/usecase/chat/chat_service.go:136-139` blanks the content only when it is read.
  - `Unsend` (`:187-196`) and its controller remove no media. The only call to `DeleteByChatID` is the upload rollback (`backend/application/usecase/chat_media/chat_media_service.go:121`).
  - The privacy page says "until you delete it" and names unsending (`frontend/app/about/(text)/privacy/page.tsx:134`, `:155`). It also says the operator holds the key (`:118`).
- **Cost:** A student unsends a private photo or text. The encrypted text, the photo and the row stay until the account or room is deleted, and the operator can still read them.
- **Fix:** In one transaction, set `message`, `gif_url` and `shared_thread_id` to NULL and delete the `chat_media` rows. Then delete the files. Do the same once for rows that already have `deleted_at`.
- **Guard:** A repository test that reads the raw row and its media after an unsend.
- **Also seen by:** access, cost, operability, records and drift.

### D-02 — Usernames are unique by exact case, but mentions look them up in lowercase

- **Severity:** high · **Effort:** M · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `D15:backend/domain/model/user/user.go:backend/infrastructure/migration/sql/0001_tables.sql:26`
- **Checked live:** reproduced: no notice for a name with a capital.
- **Anchor:** `backend/infrastructure/migration/sql/0001_tables.sql:26`
- **Evidence:**
  - The unique index is on plain `user_name`. `backend/domain/model/user/user.go:15` and `frontend/components/profile/rules.ts:10` both accept capitals, and neither lowercases.
  - The lookups compare exactly (`backend/infrastructure/repository/user/user_repository.go:133-137`, `:160-170`).
  - `backend/application/helper/notification_helper.go:97` lowercases the mentioned name, then `:68` looks it up exactly. It also ignores the id inside `@[name|id]`.
  - The `from` search filter uses ILIKE (`backend/infrastructure/repository/thread/thread_list.go:177`).
- **Cost:**
  - Nobody with a capital in their username ever gets a mention notice.
  - If "JohnDoe" exists and someone registers "johndoe", every `@JohnDoe` notice goes to johndoe.
  - The two accounts can pass for each other, and `from:` search mixes their posts.
- **Fix:** Rename existing duplicates, then replace the index with a unique one on `lower(user_name)`. Compare with `lower()` in the exists and find queries.
- **Guard:** One test registers two casings and expects a refusal. Another mentions a user with a capital in the name.

### D-03 — Two quick changes of a poll vote are both counted

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `D11:backend/infrastructure/repository/thread_poll/thread_poll_repository.go:backend/infrastructure/repository/thread_poll/thread_poll_repository.go:222-245`
- **Checked live:** reproduced: one voter, counts 4, 0, 1.
- **Anchor:** `backend/infrastructure/repository/thread_poll/thread_poll_repository.go:222-245`
- **Evidence:** The old vote is read with a plain SELECT, and the counts then move by the option that was read. `switchVote` (`:281-302`) has the same shape.
- **Cost:** On a double tap from A to B, both transactions read A, and both run A minus 1 and B plus 1. The options no longer match the votes, and nothing corrects them.
- **Fix:** Read the vote with `FOR UPDATE`, or move the counts only when `UPDATE … WHERE option_id = &lt;old&gt;` changes a row. Update the options in id order.
- **Guard:** A concurrent vote test that compares each `vote_count` with `count(*)`.

### D-04 — Community names are unique only by a check before the insert

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `D6:backend/infrastructure/repository/community/community_repository.go:backend/application/usecase/community/community_service.go:77-79`
- **Checked live:** reproduced: four requests at once made four communities.
- **Anchor:** `backend/application/usecase/community/community_service.go:77-79`
- **Evidence:**
  - The banner upload runs between the check and the insert (`:100-113`). The rename path has the same check (`:153`, `:302-311`).
  - `backend/infrastructure/repository/community/community_repository.go:57-67` compares `LOWER(name)`. No migration makes it unique (`backend/infrastructure/migration/sql/0001_tables.sql:47-61`).
- **Cost:** Two Create requests that overlap during the banner upload make two communities with one name.
- **Fix:** Add a unique index on `lower(name)`, and map its refusal to "community name already taken". It also serves the lookup.
- **Guard:** A repository test that inserts two casings.

### D-05 — Editing a community event writes the whole old row back

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `D11:backend/application/usecase/community_event/community_event_service.go:backend/infrastructure/repository/community_event/community_event_repository.go:57-59`
- **Anchor:** `backend/infrastructure/repository/community_event/community_event_repository.go:57-59`
- **Evidence:**
  - `Save(event)` writes a row that was loaded before the banner upload (`backend/application/usecase/community_event/community_event_service.go:251-284`).
  - `PinnedCommentID` and `CommentCount` are ordinary columns of that model (`backend/domain/model/community_event/community_event.go:29-30`).
- **Cost:** A comment arrives while an admin uploads a banner, and `comment_count` loses it for good. A pin changed in that time also comes back, and may point at a deleted comment because there is no foreign key.
- **Fix:** Update only the edited columns, as the campus event repository does. Add a foreign key on `pinned_comment_id` with `ON DELETE SET NULL`.
- **Guard:** A test that adds a comment between the load and the update.

### D-06 — Leaving a group chat lowers `member_count` outside the transaction and ignores the error

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `D8:backend/application/usecase/chat_room/chat_room_service.go:backend/infrastructure/repository/chat_room/chat_room_repository.go:318-333`
- **Anchor:** `backend/infrastructure/repository/chat_room/chat_room_repository.go:318-333`
- **Evidence:**
  - Adding members uses a transaction (`:283-300`), but leaving does not.
  - The count enforces the limit of 100 (`backend/application/usecase/chat_room/chat_room_service.go:104-106`, `:150`). It is read before the insert, from a cached room (`chat_room_repository.go:36-48`).
- **Cost:** If the second UPDATE fails, the count stays one too high and "group is full" comes too early. Two people adding members at once can also pass 100.
- **Fix:** Use one transaction for leaving. In `AddMembersBulk`, lock the room row and check the limit there.
- **Guard:** A test that compares `member_count` with `count(*)` after joins and leaves.

### D-07 — Deleting an account also deletes the reports that person sent

- **Severity:** medium · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `D1:backend/infrastructure/migration/sql/0017_admin.sql:backend/infrastructure/migration/sql/0001_tables.sql:464`
- **Anchor:** `backend/infrastructure/migration/sql/0001_tables.sql:464`
- **Evidence:**
  - `reporter_id` has `ON DELETE CASCADE`, and so does `notifications.report_id` (`backend/infrastructure/migration/sql/0017_admin.sql:15`). The final delete is at `backend/infrastructure/repository/user/account_deletion.go:141`.
  - Admin reviews are kept in the same case (`backend/infrastructure/migration/sql/0024_delete_account.sql:5-8`).
  - `backend/infrastructure/repository/user/account_deletion_test.go:383` checks only reports about the deleted person, not reports they sent.
- **Cost:** A victim reports someone and then deletes their account. After 30 days the open report, its kept post text, the decision and the author's "post removed" notice are gone.
- **Fix:** Make `reporter_id` nullable with `ON DELETE SET NULL`. Use a LEFT JOIN in `backend/infrastructure/repository/report/report_repository.go:42`, and show "Deleted account".
- **Guard:** Add a report sent by the deleted person to `account_deletion_test.go`.

### D-08 — "One faculty per student" and "one pinned post" are not enforced by the schema

- **Severity:** medium · **Effort:** M · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `D6:backend/application/usecase/faculty/faculty_service.go:backend/infrastructure/migration/sql/0001_tables.sql:610-614`
- **Anchor:** `backend/infrastructure/migration/sql/0001_tables.sql:610-614`
- **Evidence:**
  - The keys of `user_faculties` and both pin tables (`:269-274`, `:355-360`) allow several rows.
  - The code checks, deletes and inserts without a transaction: `backend/application/usecase/faculty/faculty_service.go:84-108`, `backend/application/usecase/community_thread_pin/community_thread_pin_service.go:52-65`, `backend/application/usecase/event_thread_pin/event_thread_pin_service.go:50-62`.
  - Chat lists join `user_faculties` directly (`backend/infrastructure/repository/chat_room/chat_room_repository.go:86-87`, `:388-389`).
  - Profile pins already use the right shape (`backend/infrastructure/migration/sql/0019_profile_pin.sql:1-4`).
- **Cost:**
  - Two overlapping saves with different faculties leave two rows, so that student shows twice in chat lists and member lists.
  - Two admins who pin at once leave a hidden second pin, which appears after the first is unpinned.
  - A failure between the delete and the insert leaves the student without a faculty.
- **Fix:** Remove extra rows, make `user_id`, `community_id` and `event_id` the primary keys, and use an upsert.
- **Guard:** Repository tests that set each one twice and expect one row.

### D-09 — "One open report per person and thing" is a count before the insert

- **Severity:** low · **Effort:** S · **Confidence:** confirmed · **Kind:** defect · **Status:** new
- **Fingerprint:** `D6:backend/infrastructure/repository/report/report_repository.go:backend/application/usecase/report/report_service.go:76-80`
- **Checked live:** reproduced: three requests at once made three reports.
- **Anchor:** `backend/application/usecase/report/report_service.go:76-80`
- **Evidence:** The count is at `backend/infrastructure/repository/report/report_repository.go:27-37`, and the table has no matching unique index (`backend/infrastructure/migration/sql/0001_tables.sql:473-477`). For You counts reports (`backend/infrastructure/repository/thread/for_you.go:102`).
- **Cost:** A double tap can store two open reports. The admin sees both, and the post is ranked down twice.
- **Fix:** Add partial unique indexes for pending reports, one per post and one per person, with `ON CONFLICT DO NOTHING`. `SetStatus` can reopen a report, so it must handle a conflict.
- **Guard:** A test with two concurrent reports.

## Noted, lower value

Paths in this list are under `backend/`. "0001" is `infrastructure/migration/sql/0001_tables.sql`, and "repo" is `infrastructure/repository`.

- **D3:** `event_action_confirmations.event_title` is `varchar(200)` (0001:281), but event titles can have 255 (0001:291). Deleting an event with a longer title leaves no audit row, and the error is dropped (`application/usecase/event/event_service.go:184`).
- **D3/D7:** There are no CHECKs on status, type, role and visibility columns, and none that an event ends after it starts (0001:193-207, 288-312). Role order relies on the alphabet (`repo/community_member/community_member_repository.go:89-94`).
- **D3:** `events.id` is `varchar(36)` holding a uuid, repeated in six child tables.
- **D4:** No query I opened uses the indexes at 0001:60, 210, 211, 212 and 521, or the type, community and event indexes on the two write-only confirmation tables (0001:189, 191, 285, 286).
- **D17:** `chat_reactions.user_id` has no index that starts with it (0001:152-159), so account deletion scans the table.
- **D5:** `LOWER(users.email)` in mention search scans all users (`repo/follow/follow_repository.go:283`). Stored emails are already lowercase.
- **D8:** `follower_count` includes people who are leaving, while the list total does not (`repo/follow/follow_repository.go:444-446`).
- **D8:** The feed score job and account deletion lock posts in no fixed order (`infrastructure/scheduler/jobs.go:20-21`, `repo/user/account_deletion.go:112-117`), while `MarkSeen` locks by id. A deadlock is possible.
- **D8:** Sending sets `last_read_chat_id` without a greater-than check (`repo/chat/chat_repository.go:45-47`), so two sends at once can move it back.
- **D11:** `ToggleMute` reads, then writes the opposite (`repo/chat_room/chat_room_repository.go:445-455`). The profile `Upsert` writes five columns from a cached copy (`repo/user_profile/user_profile_repository.go:34-48`).
- **D6:** A reply or repost is still saved when its post was deleted at the same moment (`repo/thread/thread_repository_write.go:14-17`, `:25-36`).
- **D20:** `notifications` has no retention, and rows about deleted posts stay.
- **D9:** Every migration runs in a transaction (`infrastructure/migration/migrate.go:98-111`), so `CREATE INDEX CONCURRENTLY` is impossible. After launch, a new index on `threads` blocks writes. There is no `lock_timeout`, and there are no down files.
- **D15:** Collection names are unique by exact case (0001:38), but feed names by `lower(name)` (`infrastructure/migration/sql/0021_own_feeds.sql:11`).
- **D14:** `chat_rooms.avatar_url` stores a full address (`application/usecase/chat_room/chat_room_service.go:196`), while other tables store the object name.
- **D18:** `created_at` is nullable without a default on most first tables. Changes of an account's role leave no record.
- **D19:** Unique indexes use three prefixes, and keys are named either `id` or `&lt;table&gt;_id`.
- **D2:** `users.role_id DEFAULT 1` depends on the seed order (0001:19).
- **For the reliability domain:** `Exists` caches "false" when its query fails (`repo/follow/follow_repository.go:189-195`). `RemovePost` deletes the post before it closes the reports, without one transaction (`application/usecase/report/report_service.go:142-151`).
- **Dead code:** `parsePollIDFromKey` (`repo/thread_poll/thread_poll_repository.go:335-343`).

## Probed and clean

- **D1:** Other cascades cover posts, polls, communities and rooms. `deleteAccountSQL` corrects the stored counters.
- **D3:** Times are `timestamptz` everywhere, and no money is stored.
- **D4/D17:** Indexes match the filter and order for likes, bookmarks, posts, notifications by recipient, chats by room, members and follow lists.
- **D5:** Post, people and bio search use trigram indexes.
- **D7:** Values written match values read for reports, requests and archive rules.
- **D8:** Likes, bookmarks, follows, community members, event participants, comments and reposts change with their rows in one transaction.
- **D12:** `feed_score` is rebuilt every minute, and topics are counted when asked.
- **D13:** Fast-growing tables use `bigserial`; UUID keys are only on small tables.
- **Also refuted:** private room creation, last-admin and ban locking, cursor precision, and the insights "Reposts and quotes" count.
