# Frontend — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## F-01 A failed next page or refetch replaces the open post or chat and destroys typed text

high · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `F9:frontend/src/lib/features/posts/show-post/useThread.svelte.ts:useThreadChain.failed`
- Fix: failed only without data, in five places

## F-02 Reacting, editing or deleting cancels a refetch that nothing repeats

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `F16:frontend/src/lib/features/messages/react/useReactToMessage.svelte.ts:useReaction`
- Fix: invalidate when one was cancelled

## F-03 Without a network lists say there is nothing

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `F17:frontend/src/lib/features/messages/conversation/Messages.svelte:isLoading`
- Fix: isPending

## F-04 The chat list asks for a failed page again without a stop

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `F9:frontend/src/lib/features/messages/list-chats/ChatList.svelte:useInfiniteScroll.enabled`
- Fix: stop and Try again

## F-05 A poll can go out without photos still being prepared

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `F10:frontend/src/lib/features/posts/create-post/PollFields.svelte:setImage`
- Fix: preparing per choice

## F-06 The photo viewer draws a video as a broken picture

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `F9:frontend/src/lib/features/posts/media/PhotoViewer.svelte:photos`
- Fix: isVideo

## F-07 Focus is lost when a voice note starts and ends

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `F6:frontend/src/lib/features/messages/send-message/MessageField.svelte:is-recording`
- Fix: focus Send, then the field

## F-08 An avi file is accepted and shown broken

low · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `F10:frontend/src/lib/features/posts/media/postMedia.ts:isVideo`
- Fix: remove avi

## F-09 The border of search fields is almost invisible

low · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `F6:frontend/src/styles/controls.css:.search-field`
- Fix: --ctl

## F-10 Three pin hooks read the value the change flips

low · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `F1:frontend/src/lib/features/posts/pin/usePinPost.svelte.ts:on`
- Fix: pass it

## F-11 Weights and corners outside DESIGN.md

low · S · confirmed · drift · pass 1 · **fixed**
- Fingerprint: `F14:frontend/src/styles/messages.css:.bubble`
- Fix: 600, 8 and 12 px

## F-12 A short answer of the server breaks the list of comments

low · S · confirmed · defect · pass 2 · **fixed**
- Fingerprint: `F9:frontend/src/lib/features/community-events/comment/useComments.svelte.ts:add`
- Fix: load the comments again

## F-13 A sent message can be missing while the chat still loads

low · S · confirmed · defect · pass 2 · **fixed**
- Fingerprint: `F2:frontend/src/lib/features/messages/send-message/useSendMessage.svelte.ts:short-answer`
- Fix: cancel, then load again

## F-14 Sending again with another setting can return the first post

low · S · confirmed · defect · pass 2 · **fixed**
- Fingerprint: `A9:frontend/src/lib/features/posts/create-post/useCreatePost.svelte.ts:sendOnce`
- Fix: count the settings as part of the content

## Noted, lower value

- `chatCache.ts`: a live event during the first load starts it again, so a very busy group shows the loading shape longer.
- `chatCache.ts` `updateRooms`: after a live event while the next page loads, a list of more than 20 chats goes back to its first page.
- `MessageField`: a file that is too large counts for the 24 MB until it is removed.
