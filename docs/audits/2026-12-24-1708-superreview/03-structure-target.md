# Structure target — 2026-12-24 17:08

> **Generated** 2026-12-24 17:08 local · 2026-12-24T10:08Z
> **Commit** ef87a49 on `development` · working tree clean
> **Scope** all domains · **Skill** superreview

## Basis

Source: the layout rules in `backend/CLAUDE.md` and `frontend/CLAUDE.md`. The layer-first tree stays: the records chose it.

## Material

- `backend/webapi/controller/thread/thread_controller.go:458-557` (`FormID`, `ThreadMediaFiles`, `ParseOptionalEventID`) → `backend/webapi/controller/_shared/` — post creation exists twice; 1 outside importer (community); no other path named. `FeedbackMediaFiles` (`feedback_controller.go:34`) can merge in.
- Session, avatar and user-meta key builders → one shared key package — copied session checks and keys; about 6 files; the "Kept in sync" comment goes.
- `backend/webapi/dto/{like,repost,bookmark,upload,user_profile_media}` → delete — unused DTOs; 0 importers.
- KLIPY request in `GifPicker.tsx` → `frontend/lib/services/gifs.ts` — noted item; 1 importer.
- `frontend/components/thread/{MentionText,MentionAutocomplete,threadUtils}` → `frontend/components/shared/` — folder has no feature of its own; 4 importers (`chat/Message.tsx:6`, `compose/MentionField.tsx:4`, `post/PostParts.tsx:8`, `post/PostPoll.tsx:4`).
- `frontend/components/ui/avatar.tsx` → merge into `frontend/components/shared/Avatar.tsx` — noted item; 1 importer.
- `Part` type in `frontend/components/compose/parts.ts` → `frontend/lib/` — noted item; 2 importers outside components.

Not checked: no build or test was run, so every defect comes from reading the code. Some line numbers in the length-limit and unused-code lists come from search output, not from opening the file. `*.go` in route paths means the exact file name was not recorded. Risk: files already orphaned by the first finding need a one-time bucket cleanup.

## Order

1. The import test with today's violations as its list of exceptions.
2. Shared form and key helpers.
3. Deleting unused files.
4. Small frontend moves.
