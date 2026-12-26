# Superreview ledger, part 2

The findings of `2026-12-24-1708-superreview`. They name files of the Go and Next.js app, which the rewrite in Rust and Svelte (a035e549) replaced. The sweep of 2026-12-26 looked at the new code from the start.

| Fingerprint | State | Since | Severity | Note |
|---|---|---|---|---|
| `B2:backend/go.mod:github.com/gofiber/fiber/v2` | fixed a035e549 | ef87a49 | critical | B-01 |
| `B2:backend/go.mod:golang.org/x/image` | fixed a035e549 | ef87a49 | critical | B-02 |
| `T2:backend/infrastructure/repository/thread/thread_repository_query.go:threadCached.FindAround` | fixed a035e549 | ef87a49 | critical | T-01 |
| `T3:backend/application/usecase/user_profile/user_profile_service.go:RegisterProfileRoutes` | fixed a035e549 | ef87a49 | critical | T-02 |
| `D1:backend/application/usecase/chat/chat_service.go:backend/infrastructure/repository/chat/chat_repository.go:71-76` | fixed a035e549 | ef87a49 | high | D-01 |
| `F11:frontend/components/layout/sidebar.tsx:Sidebar` | fixed a035e549 | ef87a49 | high | F-01 |
| `F10:frontend/components/compose/partfields.tsx:PartFields.addFiles` | fixed a035e549 | ef87a49 | high | F-02 |
| `G3:backend/infrastructure/repository/thread/thread_list_test.go:ThreadService.enforceReplyPermission` | fixed a035e549 | ef87a49 | high | G-01 |
| `G8:claude.md:.github/workflows` | fixed a035e549 | ef87a49 | high | G-02 |
| `I1:docker-compose.yml:services.postgres` | fixed a035e549 | ef87a49 | high | I-01 |
| `M6:backend/application/usecase/verification/verification_service.go:VerificationService.SendCode` | fixed a035e549 | ef87a49 | high | M-01 |
| `O8:docs/going_live.md:docs/GOING_LIVE.md` | fixed a035e549 | ef87a49 | high | O-01 |
| `R10:backend/webapi/controller/thread/thread_controller.go:ThreadController.Delete` | fixed a035e549 | ef87a49 | high | R-01 |
| `R10:backend/application/usecase/user_profile/user_profile_service.go:UserProfileService.UpsertProfile` | fixed a035e549 | ef87a49 | high | R-02 |
| `R8:backend/application/usecase/user_profile/user_profile_service.go:UserProfileService.UpsertProfile` | fixed a035e549 | ef87a49 | high | R-03 |
| `S7:backend/infrastructure/scheduler/scheduler.go:scheduler.runOnce` | fixed a035e549 | ef87a49 | high | S-01 |
| `S3:backend/webapi/controller/community_event/community_event_controller.go:CommunityEventService.resolveInvitees` | fixed a035e549 | ef87a49 | high | S-02 |
| `S4:backend/webapi/controller/chat/chat_controller.go:ChatController.MarkRead` | fixed a035e549 | ef87a49 | high | S-03 |
| `T2:backend/application/usecase/chat/chat_service.go:ChatService.UpdateMessage` | fixed a035e549 | ef87a49 | high | T-03 |
| `T5:frontend/app/auth/set-session/route.ts:POST` | fixed a035e549 | ef87a49 | high | T-04 |
| `T8:backend/application/usecase/storage/storage_service.go:StorageUsecase.Upload` | fixed a035e549 | ef87a49 | high | T-05 |
| `W2:frontend/components/compose/emojipanel.tsx:EmojiPanel` | fixed a035e549 | ef87a49 | high | W-01 |
| `D15:backend/domain/model/user/user.go:backend/infrastructure/migration/sql/0001_tables.sql:26` | fixed a035e549 | ef87a49 | high | D-02 |
| `G4:backend/application/usecase/chat_room/chat_room_service.go:ChatService` | fixed a035e549 | ef87a49 | high | G-03 |
| `G10:backend/application/usecase/auth/auth_service.go:AuthService.Register` | fixed a035e549 | ef87a49 | high | G-04 |
| `G4:backend/application/usecase/community/community_member_service.go:CommunityMemberService` | fixed a035e549 | ef87a49 | high | G-05 |
| `G4:frontend/package.json:frontend/lib` | fixed a035e549 | ef87a49 | high | G-06 |
| `M6:backend/webapi/middleware/auth_middleware.go:writeLimiter` | fixed a035e549 | ef87a49 | high | M-02 |
| `O7:backend/application/usecase/email/email_service.go:EmailService.StartWorker` | fixed a035e549 | ef87a49 | high | O-02 |
| `P1:backend/infrastructure/repository/thread/thread_list.go:P1, P15. `threadCached.list`, the path for 500 owners or few` | fixed a035e549 | ef87a49 | high | P-01 |
| `R10:backend/webapi/controller/thread/thread_controller.go:ThreadController.Create` | fixed a035e549 | ef87a49 | high | R-04 |
| `R12:backend/cmd/bootstrap/server.go:bootstrap.Serve` | fixed a035e549 | ef87a49 | high | R-05 |
| `Y4:backend/application/usecase/auth/auth_service.go:AuthService.revokeSessions` | fixed a035e549 | ef87a49 | high | Y-01 |
| `Y6:backend/application/usecase/email/email_service.go:EmailService.QueueMail` | fixed a035e549 | ef87a49 | high | Y-02 |
| `B5:backend/go.mod:go` | fixed a035e549 | ef87a49 | medium | B-03 |
| `B4:claude.md:the pre-commit rule in `CLAUDE.md`; `.github/workflows/` | fixed a035e549 | ef87a49 | medium | B-04 |
| `B5:frontend/package.json:the three `FROM node:20` stages in `frontend/Dockerfile` | fixed a035e549 | ef87a49 | medium | B-05 |
| `C2:backend/infrastructure/repository/profile_field_change/profile_field_change_repository.go:ProfileFieldChangeRepository.HistoryByUserField` | fixed a035e549 | ef87a49 | medium | C-01 |
| `C9:backend/infrastructure/repository/follow/follow_repository.go:followRepository.Exists` | fixed a035e549 | ef87a49 | medium | C-02 |
| `C12:backend/infrastructure/repository/chat_room/chat_room_repository.go:ChatRoomRepository.DeleteGroup` | fixed a035e549 | ef87a49 | medium | C-03 |
| `C2:docs/going_live.md:docs/GOING_LIVE.md` | fixed a035e549 | ef87a49 | medium | C-04 |
| `C6:docs/going_live.md:docs/GOING_LIVE.md` | fixed a035e549 | ef87a49 | medium | C-05 |
| `D11:backend/infrastructure/repository/thread_poll/thread_poll_repository.go:backend/infrastructure/repository/thread_poll/thread_poll_repository.go:222-245` | fixed a035e549 | ef87a49 | medium | D-03 |
| `D6:backend/infrastructure/repository/community/community_repository.go:backend/application/usecase/community/community_service.go:77-79` | fixed a035e549 | ef87a49 | medium | D-04 |
| `D11:backend/application/usecase/community_event/community_event_service.go:backend/infrastructure/repository/community_event/community_event_repository.go:57-59` | fixed a035e549 | ef87a49 | medium | D-05 |
| `D8:backend/application/usecase/chat_room/chat_room_service.go:backend/infrastructure/repository/chat_room/chat_room_repository.go:318-333` | fixed a035e549 | ef87a49 | medium | D-06 |
| `D1:backend/infrastructure/migration/sql/0017_admin.sql:backend/infrastructure/migration/sql/0001_tables.sql:464` | fixed a035e549 | ef87a49 | medium | D-07 |
| `E8:frontend/lib/livesocket.ts:openLiveSocket` | fixed a035e549 | ef87a49 | medium | E-01 |
| `E1:backend/cmd/main.go:main` | fixed a035e549 | ef87a49 | medium | E-02 |
| `F10:frontend/components/compose/parts.ts:POST_MB` | fixed a035e549 | ef87a49 | medium | F-03 |
| `F9:frontend/components/profile/editprofile.tsx:EditProfile` | fixed a035e549 | ef87a49 | medium | F-04 |
| `F9:frontend/components/share/sharemodal.tsx:ShareModal` | fixed a035e549 | ef87a49 | medium | F-05 |
| `F2:frontend/stores/chatstore.ts:chatStore.setTyping` | fixed a035e549 | ef87a49 | medium | F-06 |
| `F6:frontend/components/profile/profileview.tsx:FollowButton` | fixed a035e549 | ef87a49 | medium | F-07 |
| `G7:backend/infrastructure/testdb/testdb.go:testdb.Open` | fixed a035e549 | ef87a49 | medium | G-07 |
| `G2:backend/infrastructure/repository/user/account_deletion_test.go:account_deletion_test.go` | fixed a035e549 | ef87a49 | medium | G-08 |
| `G9:backend/webapi/middleware/uploads_test.go:TestUploads` | fixed a035e549 | ef87a49 | medium | G-09 |
| `I11:frontend/next.config.ts:frontend/Dockerfile `runner` stage` | fixed a035e549 | ef87a49 | medium | I-02 |
| `I8:backend/.gitignore:backend/Dockerfile `COPY . .` | fixed a035e549 | ef87a49 | medium | I-03 |
| `I8:docs/going_live.md:root `.gitignore` | fixed a035e549 | ef87a49 | medium | I-04 |
| `K2:frontend/app/about/(text)/privacy/page.tsx:Privacy page, "What we keep"` | fixed a035e549 | ef87a49 | medium | K-01 |
| `K8:docs/going_live.md:docs/GOING_LIVE.md` | fixed a035e549 | ef87a49 | medium | K-02 |
| `K3:docs/api-coverage-report.md:docs/api-coverage-report.md` | fixed a035e549 | ef87a49 | medium | K-03 |
| `K5:docs/about_technical_implementation.md:docs/about_technical_implementation.md` | fixed a035e549 | ef87a49 | medium | K-04 |
| `M5:backend/application/usecase/chat_room/chat_room_service.go:ChatRoomService.UpdateGroup` | fixed a035e549 | ef87a49 | medium | M-03 |
| `M4:docs/going_live.md:docs/GOING_LIVE.md step 3` | fixed a035e549 | ef87a49 | medium | M-04 |
| `O2:backend/cmd/bootstrap/server.go:NewServer` | fixed a035e549 | ef87a49 | medium | O-03 |
| `O6:backend/cmd/bootstrap/server.go:Serve` | fixed a035e549 | ef87a49 | medium | O-04 |
| `O2:frontend/app/layout.tsx:frontend/app/layout.tsx` | fixed a035e549 | ef87a49 | medium | O-05 |
| `O5:docs/going_live.md:docs/GOING_LIVE.md` | fixed a035e549 | ef87a49 | medium | O-06 |
| `O3:backend/application/usecase/event/event_service.go:EventService.Delete` | fixed a035e549 | ef87a49 | medium | O-07 |
| `P6:backend/webapi/controller/_shared/posts.go:P6. `Posts.Items`, `GetChain` | fixed a035e549 | ef87a49 | medium | P-02 |
| `P5:backend/infrastructure/repository/chat/chat_repository.go:P5 (related; same database, no remote call). `ChatRepository` | fixed a035e549 | ef87a49 | medium | P-03 |
| `P1:backend/infrastructure/repository/thread/for_you.go:P1. `forYouPoolSQL` | fixed a035e549 | ef87a49 | medium | P-04 |
| `P2:backend/infrastructure/scheduler/jobs.go:P2. `SeenPosts`, `idx_post_seen_at` | fixed a035e549 | ef87a49 | medium | P-05 |
| `R8:backend/application/usecase/auth/auth_service.go:AuthService.RefreshToken` | fixed a035e549 | ef87a49 | medium | R-06 |
| `R6:backend/application/usecase/event/event_service.go:eventRepository.Update` | fixed a035e549 | ef87a49 | medium | R-07 |
| `R2:backend/infrastructure/storage/cos_client.go:NewCOSClient` | fixed a035e549 | ef87a49 | medium | R-08 |
| `R1:backend/infrastructure/repository/follow/follow_repository.go:GetUserStat` | fixed a035e549 | ef87a49 | medium | R-09 |
| `S4:backend/application/usecase/notification/notification_service.go:activityChanged` | fixed a035e549 | ef87a49 | medium | S-04 |
| `S6:backend/application/usecase/email/email_service.go:EmailService.StartWorker` | fixed a035e549 | ef87a49 | medium | S-05 |
| `S8:backend/infrastructure/repository/user/account_deletion.go:UserRepository.DeleteAccount` | fixed a035e549 | ef87a49 | medium | S-06 |
| `S5:backend/infrastructure/migration/sql/0001_tables.sql:table `notifications` | fixed a035e549 | ef87a49 | medium | S-07 |
| `S4:frontend/lib/livesocket.ts:openLiveSocket` | fixed a035e549 | ef87a49 | medium | S-08 |
| `T6:backend/webapi/middleware/auth_middleware.go:middleware.OptionalAuth` | fixed a035e549 | ef87a49 | medium | T-06 |
| `T2:backend/application/usecase/community/community_service.go:CommunityService.Update` | fixed a035e549 | ef87a49 | medium | T-07 |
| `T2:backend/infrastructure/repository/community_member/community_member_repository.go:removeMember` | fixed a035e549 | ef87a49 | medium | T-08 |
| `T11:frontend/next.config.ts:nextConfig` | fixed a035e549 | ef87a49 | medium | T-09 |
| `W1:frontend/components/post/postparts.tsx:PostHead` | fixed a035e549 | ef87a49 | medium | W-02 |
| `W4:frontend/app/page.tsx:.new-posts` | fixed a035e549 | ef87a49 | medium | W-03 |
| `W9:frontend/components/chat/messages.tsx:Messages` | fixed a035e549 | ef87a49 | medium | W-04 |
| `W8:backend/infrastructure/storage/cos_client.go:COSStorage.Upload` | fixed a035e549 | ef87a49 | medium | W-05 |
| `Y12:docs/going_live.md:docs/GOING_LIVE.md` | fixed a035e549 | ef87a49 | medium | Y-03 |
| `A3:backend/webapi/controller/thread/thread_controller.go:A3, A6` | fixed a035e549 | ef87a49 | medium | A-01 |
| `A3:frontend/components/profile/rules.ts:A3, backend rule 1 (`backend/CLAUDE.md:230`)` | fixed a035e549 | ef87a49 | medium | A-02 |
| `A1:backend/domain/repository/community/i_repository.go:A1, backend rule 3` | fixed a035e549 | ef87a49 | medium | A-03 |
| `A3:backend/application/usecase/auth/auth_service.go:A3` | fixed a035e549 | ef87a49 | medium | A-04 |
| `C3:backend/infrastructure/repository/thread_media/thread_media_repository.go:cache-aside fills in `ThreadMediaRepository`, `userFacultyRe` | fixed a035e549 | ef87a49 | medium | C-06 |
| `D6:backend/application/usecase/faculty/faculty_service.go:backend/infrastructure/migration/sql/0001_tables.sql:610-614` | fixed a035e549 | ef87a49 | medium | D-08 |
| `E1:backend/application/helper/notification_helper.go:inBackground` | fixed a035e549 | ef87a49 | medium | E-03 |
| `E5:backend/webapi/socket/socket.go:Hub.EndSessions` | fixed a035e549 | ef87a49 | medium | E-04 |
| `E3:backend/webapi/controller/chat/chat_controller.go:ChatController.Send` | fixed a035e549 | ef87a49 | medium | E-05 |
| `F10:frontend/components/profile/editprofile.tsx:EditProfile.submit` | fixed a035e549 | ef87a49 | medium | F-08 |
| `F11:frontend/components/auth/authguard.tsx:AuthGuard` | fixed a035e549 | ef87a49 | medium | F-09 |
| `F6:frontend/claude.md:disabled={...isPending}` | fixed a035e549 | ef87a49 | medium | F-10 |
| `K2:frontend/app/about/(text)/terms/page.tsx:docs/GOING_LIVE.md` | fixed a035e549 | ef87a49 | medium | K-05 |
| `K2:docs/database_schema.md:docs/DATABASE_SCHEMA.md` | fixed a035e549 | ef87a49 | medium | K-06 |
| `O2:backend/webapi/controller/_shared/ctrl_helpers.go:safeErrorMessage` | fixed a035e549 | ef87a49 | medium | O-08 |
| `P1:backend/application/usecase/chat_room/chat_room_service.go:P1. `checkNewMembers`, `AddMemberToGroup`, `resolveInvitees` | fixed a035e549 | ef87a49 | medium | P-06 |
| `P6:backend/application/usecase/chat_room/chat_room_service.go:P6. `ChatRoomService.DeleteGroup`, `DELETE` on a group` | fixed a035e549 | ef87a49 | medium | P-07 |
| `P3:backend/infrastructure/repository/explore/explore_repository.go:P3. `FindMutualSuggestions`, `useSuggestedPeoplePreview` | fixed a035e549 | ef87a49 | medium | P-08 |
| `R4:frontend/hooks/chat/usesendmessage.ts:useSendMessage` | fixed a035e549 | ef87a49 | medium | R-10 |
| `S5:backend/infrastructure/cache/cache.go:Cache.RegisterCacheKey` | fixed a035e549 | ef87a49 | medium | S-09 |
| `S8:backend/infrastructure/repository/thread/feed_signals.go:threadCached.MarkSeen` | fixed a035e549 | ef87a49 | medium | S-10 |
| `T5:backend/application/usecase/auth/auth_service.go:AuthService.RefreshToken` | fixed a035e549 | ef87a49 | medium | T-10 |
| `T6:frontend/lib/compressimage.ts:compressImage` | fixed a035e549 | ef87a49 | medium | T-11 |
| `W2:frontend/app/layout.tsx:MainWrapper` | fixed a035e549 | ef87a49 | medium | W-06 |
| `W1:frontend/components/auth/authguard.tsx:AuthGuard` | fixed a035e549 | ef87a49 | medium | W-07 |
| `W7:frontend/app/thread/[id]/page.tsx:PostPage` | fixed a035e549 | ef87a49 | medium | W-08 |
| `W1:frontend/components/profile/profileview.tsx:ProfileView` | fixed a035e549 | ef87a49 | medium | W-09 |
| `A1:backend/webapi/utils/feed_builder.go:A1, backend rules 2 and 4 (`backend/CLAUDE.md:231,233`)` | fixed a035e549 | ef87a49 | medium | A-05 |
| `W10:frontend/components/feed/postlist.tsx:PostList` | fixed a035e549 | ef87a49 | medium | W-10 |
| `Y8:backend/webapi/controller/_shared/ctrl_helpers.go:ctrlshared.HandleServiceError` | fixed a035e549 | ef87a49 | medium | Y-04 |
| `A7:backend/domain/model/thread_media/thread_media.go:A7` | fixed a035e549 | ef87a49 | low | A-06 |
| `B5:-:runtime stage of `backend/Dockerfile` | fixed a035e549 | ef87a49 | low | B-06 |
| `B2:frontend/package.json:scripts.build` | fixed a035e549 | ef87a49 | low | B-07 |
| `B6:claude.md:the pre-commit rule in `CLAUDE.md` | fixed a035e549 | ef87a49 | low | B-08 |
| `B1:backend/go.mod:github.com/gofiber/helmet/v2` | fixed a035e549 | ef87a49 | low | B-09 |
| `B2:frontend/package.json:eslint-config-next` | fixed a035e549 | ef87a49 | low | B-10 |
| `B4:.github/workflows/deploy.yml:uses:` | fixed a035e549 | ef87a49 | low | B-11 |
| `C10:backend/infrastructure/cache/cache.go:facultyLocationRepository.InvalidateFacultyLocations` | fixed a035e549 | ef87a49 | low | C-07 |
| `C3:backend/infrastructure/repository/event/event_repository.go:eventRepository.Delete` | fixed a035e549 | ef87a49 | low | C-08 |
| `C1:backend/claude.md:backend/CLAUDE.md` | fixed a035e549 | ef87a49 | low | C-09 |
| `D6:backend/infrastructure/repository/report/report_repository.go:backend/application/usecase/report/report_service.go:76-80` | fixed a035e549 | ef87a49 | low | D-09 |
| `E10:backend/infrastructure/scheduler/scheduler.go:scheduler.Start` | fixed a035e549 | ef87a49 | low | E-06 |
| `E10:backend/infrastructure/scheduler/leaderboard.go:Leaderboard` | fixed a035e549 | ef87a49 | low | E-07 |
| `F9:frontend/hooks/useusersettings.ts:useUpdateUserTheme` | fixed a035e549 | ef87a49 | low | F-11 |
| `F4:frontend/hooks/useupdateprofile.ts:useUpdateProfile` | fixed a035e549 | ef87a49 | low | F-12 |
| `I9:-:backend/Dockerfile final stage` | fixed a035e549 | ef87a49 | low | I-05 |
| `I9:-:frontend/Dockerfile `runner` stage` | fixed a035e549 | ef87a49 | low | I-06 |
| `K2:frontend/app/about/(text)/news/sunibgram-enters-beta/page.tsx:BetaNewsPage` | fixed a035e549 | ef87a49 | low | K-07 |
| `K8:docs/going_live.md:frontend/Dockerfile` | fixed a035e549 | ef87a49 | low | K-08 |
| `M6:frontend/components/chat/gifpicker.tsx:GifPicker` | fixed a035e549 | ef87a49 | low | M-05 |
| `M2:backend/cmd/bootstrap/database.go:scheduler.Leaderboard` | fixed a035e549 | ef87a49 | low | M-06 |
| `P12:backend/infrastructure/repository/thread/reactions.go:P12, P14. The reactions list` | fixed a035e549 | ef87a49 | low | P-09 |
| `S1:backend/infrastructure/storage/cos_client.go:COSStorage.GeneratePresignedURL` | fixed a035e549 | ef87a49 | low | S-11 |
| `W12:frontend/package.json:frontend/package.json` | fixed a035e549 | ef87a49 | low | W-11 |
| `A4:backend/domain/repository/cache/i_repository.go:A4, A7` | fixed a035e549 | ef87a49 | low | A-07 |
| `A5:backend/domain/service/storage/i_service.go:A5, A3` | fixed a035e549 | ef87a49 | low | A-08 |
| `A7:backend/webapi/router/community/community_routes.go:A7` | fixed a035e549 | ef87a49 | low | A-09 |
| `M5:backend/cmd/bootstrap/database.go:scheduler.StartJobs` | fixed a035e549 | ef87a49 | low | M-07 |
| `P6:backend/application/usecase/user_profile/user_profile_service.go:P6. `UserProfileService.GetProfile` | fixed a035e549 | ef87a49 | low | P-10 |
| `W3:frontend/components/chat/message.tsx:Photos` | fixed a035e549 | ef87a49 | low | W-12 |
| `Y5:backend/infrastructure/config/db.go:config.newPostgres` | fixed a035e549 | ef87a49 | low | Y-05 |
