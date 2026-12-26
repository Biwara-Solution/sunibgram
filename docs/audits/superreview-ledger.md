# Superreview ledger

One row per finding ever filed. IDs are from `2026-12-26-0039-superreview`. `fixed` means: in the commit that added this row.
The findings of `2026-12-24-1708-superreview` are in [superreview-ledger-2.md](superreview-ledger-2.md).

| Fingerprint | State | Since | Severity | Note |
|---|---|---|---|---|
| `F9:frontend/src/lib/features/posts/show-post/useThread.svelte.ts:useThreadChain.failed` | fixed | b9bb4692 | high | F-01 |
| `I1:docker-compose.yml:services.app.ulimits` | fixed | b9bb4692 | high | I-01 |
| `O8:backend/src/app/health.rs:health` | fixed | b9bb4692 | high | O-01 |
| `Y7:backend/src/platform/http/mod.rs:Form::from_request` | fixed | b9bb4692 | high | Y-01 |
| `A9:backend/src/features/people/edit_profile/mod.rs:faculty_id` | fixed | b9bb4692 | medium | A-01 |
| `A3:backend/src/platform/http/layers.rs:MOST_UPLOAD` | fixed | b9bb4692 | medium | A-02 |
| `B5:backend/.cargo/config.toml:SQLX_OFFLINE` | fixed | b9bb4692 | medium | B-01 |
| `B4:.github/workflows/checks.yml:schedule` | fixed | b9bb4692 | medium | B-02 |
| `C3:backend/src/platform/cache/copies.rs:fill` | fixed | b9bb4692 | medium | C-01 |
| `E8:frontend/src/lib/features/messages/chatCache.ts:addMessage` | fixed | b9bb4692 | medium | E-01 |
| `E8:frontend/src/lib/platform/live/liveSocket.ts:connectNow` | fixed | b9bb4692 | medium | E-02 |
| `E1:backend/src/features/auth/delete_account/mod.rs:delete_due` | fixed | b9bb4692 | medium | E-03 |
| `F16:frontend/src/lib/features/messages/react/useReactToMessage.svelte.ts:useReaction` | fixed | b9bb4692 | medium | F-02 |
| `F17:frontend/src/lib/features/messages/conversation/Messages.svelte:isLoading` | fixed | b9bb4692 | medium | F-03 |
| `F9:frontend/src/lib/features/messages/list-chats/ChatList.svelte:useInfiniteScroll.enabled` | fixed | b9bb4692 | medium | F-04 |
| `F10:frontend/src/lib/features/posts/create-post/PollFields.svelte:setImage` | fixed | b9bb4692 | medium | F-05 |
| `F9:frontend/src/lib/features/posts/media/PhotoViewer.svelte:photos` | fixed | b9bb4692 | medium | F-06 |
| `F6:frontend/src/lib/features/messages/send-message/MessageField.svelte:is-recording` | fixed | b9bb4692 | medium | F-07 |
| `G6:backend/tests/platform/cache/mod.rs:after_many_changes_at_once_every_copy_equals_the_database` | fixed | b9bb4692 | medium | G-01 |
| `G2:backend/tests/auth/delete_account/mod.rs:a_due_account_goes_with_everything_of_it_and_the_counts_of_others_go_down` | fixed | b9bb4692 | medium | G-02 |
| `G1:backend/tests/database/schema/mod.rs:every_table_says_what_it_is` | fixed | b9bb4692 | medium | G-03 |
| `G4:frontend/src/lib/platform/photos/compressImage.ts:compressImage` | fixed | b9bb4692 | medium | G-05 |
| `I7:backend/src/platform/db.rs:migrate` | fixed | b9bb4692 | medium | I-02 |
| `I6:docker-compose.yml:services.app` | fixed | b9bb4692 | medium | I-04 |
| `I11:backend/src/platform/mail.rs:from` | fixed | b9bb4692 | medium | I-05 |
| `I11:docs/GOING_LIVE.md:TRUSTED_PROXIES` | fixed | b9bb4692 | medium | I-06 |
| `I11:docs/GOING_LIVE.md:PUBLIC_KLIPY_API_KEY` | fixed | b9bb4692 | medium | I-09 |
| `K8:backend/CLAUDE.md:TEST_REDIS_ADDR` | fixed | b9bb4692 | medium | K-01 |
| `K2:frontend/src/lib/features/about/texts/en/privacy.ts:ip-minutes` | fixed | b9bb4692 | medium | K-02 |
| `K2:frontend/src/lib/features/about/texts/en/privacy.ts:crash-reports` | fixed | b9bb4692 | medium | K-03 |
| `K2:frontend/src/lib/features/about/texts/en/privacy.ts:private-profile` | fixed | b9bb4692 | medium | K-04 |
| `K8:docs/database.md:counts.sql` | fixed | b9bb4692 | medium | K-05 |
| `M6:backend/src/platform/http/layers.rs:is_form` | fixed | b9bb4692 | medium | M-01 |
| `M6:backend/src/features/auth/login/mod.rs:alert` | fixed | b9bb4692 | medium | M-03 |
| `M5:backend/src/platform/files.rs:Files::drop` | fixed | b9bb4692 | medium | M-04 |
| `O11:backend/src/app/health.rs:log_numbers` | fixed | b9bb4692 | medium | O-02 |
| `O8:backend/src/platform/files.rs:delete_waiting` | fixed | b9bb4692 | medium | O-03 |
| `O7:backend/src/features/auth/export_account/mod.rs:PARTS` | fixed | b9bb4692 | medium | O-06 |
| `P2:backend/src/features/posts/filter.rs:Filter::write faculty` | disproved | b9bb4692 | medium | P-01. Measured on 10,000 students and 200,000 posts: 1576 against 1588 pages read, 10 against 6 ms. No gain. |
| `R4:backend/src/features/messages/send_message/mod.rs:send` | fixed | b9bb4692 | medium | R-01 |
| `R10:backend/src/features/people/block/mod.rs:block` | fixed | b9bb4692 | medium | R-03 |
| `R10:backend/src/features/reports/answer_report/mod.rs:remove_post` | fixed | b9bb4692 | medium | R-04 |
| `R2:frontend/src/lib/platform/session/refreshClient.ts:refresh` | fixed | b9bb4692 | medium | R-05 |
| `R10:backend/src/features/posts/like/mod.rs:unlike` | fixed | b9bb4692 | medium | R-07 |
| `S3:backend/src/platform/live.rs:Live::connect` | fixed | b9bb4692 | medium | S-01 |
| `S3:backend/src/features/messages/react/mod.rs:react` | fixed | b9bb4692 | medium | S-02 |
| `T1:backend/src/features/posts/visible.rs:why_hidden` | fixed | b9bb4692 | medium | T-01 |
| `T2:backend/src/features/posts/edit_post/mod.rs:edit` | fixed | b9bb4692 | medium | T-02 |
| `C7:backend/src/app/site.rs:website` | fixed | b9bb4692 | medium | W-01 |
| `W8:backend/src/app/site.rs:page` | fixed | b9bb4692 | medium | W-02 |
| `W2:frontend/src/hooks.client.ts:vite:preloadError` | fixed | b9bb4692 | medium | W-03 |
| `Y7:backend/src/app/health.rs:status` | disproved | b9bb4692 | medium | Y-02. The load balancer of Tencent sends to all servers when all are unhealthy (https://intl.cloud.tencent.com/document/product/214/6097), so 503 is right. |
| `Y7:backend/src/platform/http/mod.rs:reserve` | fixed | b9bb4692 | medium | Y-04 |
| `Y7:backend/src/platform/http/mod.rs:FORMS` | fixed | b9bb4692 | medium | Y-05 |
| `G4:frontend/src/lib/features/messages/chatCache.ts:tests` | fixed | b9bb4692 | medium | G-04 |
| `I7:docker-compose.yml:services.app.build` | fixed | b9bb4692 | medium | I-03 |
| `M4:docs/GOING_LIVE.md:step 3` | fixed | b9bb4692 | medium | M-02 |
| `O3:backend/src/platform/http/layers.rs:admins_only` | fixed | b9bb4692 | medium | O-04 |
| `O7:docs/GOING_LIVE.md:copy-of-their-data` | fixed | b9bb4692 | medium | O-05 |
| `R4:backend/src/features/messages/mod.rs:routes` | fixed | b9bb4692 | medium | R-02 |
| `P1:backend/src/features/people/settings/mod.rs:set_private` | fixed | b9bb4692 | medium | S-03 |
| `W1:frontend/build/200.html:modulepreload` | fixed | b9bb4692 | medium | W-04. `200.html` names all files of Home, and HTTP/2 is in the guide. |
| `A9:frontend/src/lib/platform/errors/errorText.ts:TEXTS` | fixed | b9bb4692 | low | A-03 |
| `A3:backend/src/features/events/form.rs:read_time` | fixed | b9bb4692 | low | A-05 |
| `B6:frontend/package.json:scripts` | fixed | b9bb4692 | low | B-04 |
| `B7:frontend/eslint.config.js:ts.config` | fixed | b9bb4692 | low | B-05 |
| `C7:frontend/src/lib/features/people/follow/useFollowUser.svelte.ts:setFollowing` | fixed | b9bb4692 | low | C-02 |
| `C2:backend/src/features/communities/community.rs:changed_for` | fixed | b9bb4692 | low | C-03 |
| `C9:backend/src/features/admin/clear_cache/mod.rs:KEPT` | fixed | b9bb4692 | low | C-04 |
| `C6:docker-compose.yml:redis` | fixed | b9bb4692 | low | C-05 |
| `D11:backend/src/features/posts/create_post/mod.rs:check_member-before-store_all` | fixed | b9bb4692 | low | D-01 |
| `E1:backend/src/features/people/follow/mod.rs:follow` | fixed | b9bb4692 | low | E-04 |
| `E4:backend/src/platform/mail.rs:work` | fixed | b9bb4692 | low | E-05 |
| `E8:backend/src/platform/live.rs:MOST_OF_ONE` | fixed | b9bb4692 | low | E-06 |
| `F10:frontend/src/lib/features/posts/media/postMedia.ts:isVideo` | fixed | b9bb4692 | low | F-08 |
| `F6:frontend/src/styles/controls.css:.search-field` | fixed | b9bb4692 | low | F-09 |
| `F1:frontend/src/lib/features/posts/pin/usePinPost.svelte.ts:on` | fixed | b9bb4692 | low | F-10 |
| `F14:frontend/src/styles/messages.css:.bubble` | fixed | b9bb4692 | low | F-11 |
| `F9:frontend/src/lib/features/community-events/comment/useComments.svelte.ts:add` | fixed | b9bb4692 | low | F-12 |
| `F2:frontend/src/lib/features/messages/send-message/useSendMessage.svelte.ts:short-answer` | fixed | b9bb4692 | low | F-13 |
| `A9:frontend/src/lib/features/posts/create-post/useCreatePost.svelte.ts:sendOnce` | fixed | b9bb4692 | low | F-14 |
| `G4:backend/src/features/messages/delete_group/mod.rs:delete_group` | fixed | b9bb4692 | low | G-06 |
| `G1:backend/tests/structure/mod.rs:folders` | fixed | b9bb4692 | low | G-07 |
| `G2:backend/tests/database/schema/mod.rs:DRIFT.contains` | fixed | b9bb4692 | low | G-08 |
| `G6:backend/tests/platform/cache/mod.rs:unfollow` | fixed | b9bb4692 | low | G-09 |
| `G6:frontend/tests/browser/gif/gif.spec.ts:octa` | fixed | b9bb4692 | low | G-10 |
| `I11:backend/src/platform/config.rs:Config::from_env` | fixed | b9bb4692 | low | I-07 |
| `I11:docker-compose.yml:PORT` | fixed | b9bb4692 | low | I-08 |
| `K1:docs/database.md:tables-rules` | fixed | b9bb4692 | low | K-06 |
| `K2:docs/system_design.md:512-requests` | fixed | b9bb4692 | low | K-07 |
| `K2:frontend/src/lib/features/about/texts/en/privacy.ts:klipy` | fixed | b9bb4692 | low | K-08 |
| `K8:frontend/CLAUDE.md:photo-sizes` | fixed | b9bb4692 | low | K-09 |
| `K7:.claude/settings.json:permissions` | fixed | b9bb4692 | low | K-10 |
| `R11:docs/system_design.md:without-redis` | fixed | b9bb4692 | low | K-11 |
| `M8:docs/GOING_LIVE.md:step 4` | fixed | b9bb4692 | low | M-05 |
| `P2:backend/src/features/posts/filter.rs:Filter::write words` | disproved | b9bb4692 | low | P-02. Measured on the same data: a search for `zq` took 0.4 to 0.6 s and whole words 0.05 s, but then part of a word finds nothing, which a test expects. Too rare to change what a search finds. |
| `P13:backend/src/features/feeds/feed.rs:open` | fixed | b9bb4692 | low | P-03 |
| `R5:backend/src/features/communities/update_community/mod.rs:update` | fixed | b9bb4692 | low | R-06 |
| `R10:backend/src/features/reports/answer_report/mod.rs:remove_post lock` | fixed | b9bb4692 | low | R-08 |
| `S10:backend/src/platform/live.rs:Live::apply` | fixed | b9bb4692 | low | S-04 |
| `R8:backend/src/features/messages/react/mod.rs:count` | fixed | b9bb4692 | low | S-05 |
| `T2:backend/src/features/people/list_followers/mod.rs:people_around` | fixed | b9bb4692 | low | T-03 |
| `W5:frontend/src/hooks.server.ts:preload` | fixed | b9bb4692 | low | W-05 |
| `W6:frontend/src/styles/app.css:about` | fixed | b9bb4692 | low | W-06 |
| `W4:frontend/src/lib/features/explore/suggest-people/PeopleYouMayKnow.svelte:people` | fixed | b9bb4692 | low | W-07 |
| `Y10:backend/src/features/auth/rules.rs:ENDINGS` | tracked | b9bb4692 | low | Y-03. `docs/system_design.md` says that it is not decided, and to decide it before a second university gets in. |
| `A7:backend/src/features/collections/mod.rs:show_collection::one` | fixed | b9bb4692 | low | A-04. The banner of a profile is gone too, with migration 0004. |
| `B8:.github/workflows/checks.yml:browser` | fixed | b9bb4692 | low | B-03 |
