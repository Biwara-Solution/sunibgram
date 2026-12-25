<script lang="ts">
  import { goto } from '$app/navigation';
  import Avatar from '#lib/ui/avatar/Avatar.svelte';
  import FacultyTag from '#lib/features/people/faculty/FacultyTag.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import { useCreatePrivateRoom } from '#lib/features/messages/open-chat/useOpenChat.svelte.ts';
  import { usePeopleHints } from '#lib/features/explore/search/useSearch.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import type { ChatRoom } from '#lib/features/messages/room.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import { toastError } from '#lib/platform/errors/toastError.ts';
  import RowsLoading from './RowsLoading.svelte';

  /** Someone found by the search. A conversation that exists already opens again. */
  let { words, rooms, openId }: { words: string; rooms: ChatRoom[]; openId: number | null } = $props();
  const open = useCreatePrivateRoom();
  const peopleHintsResult = usePeopleHints(() => words);
  const { data, isLoading, isError, refetch } = $derived(peopleHintsResult);
  const known = $derived(new Set(rooms.map((r) => r.other_user?.user_id)));
  const people = $derived((data?.data ?? []).filter((p) => p.userId !== auth.user?.id && !known.has(p.userId)));
</script>

{#if isLoading}
  <RowsLoading />
{:else if isError}
  <p role="alert" class="messages-day">
    Couldn't search people.
    <button type="button" class="link" onclick={() => void refetch()}> Try again</button>
  </p>
{:else if people.length === 0}
  {#if rooms.length === 0}
    <Empty title="Nothing found" text={`No person or conversation with “${words}”.`} />
  {/if}
{:else}
  {#each people as p (p.userId)}
    <button
      type="button"
      class="chat-row"
      {...offWhile(open.isPending)}
      onclick={() =>
        open.mutate(p.userId, {
          onSuccess: ({ room_id }) => void goto(`/messages?room=${room_id}`, { replace: !!openId }),
          onError: (error) => toastError(error, "Couldn't open the conversation."),
        })}
    >
      <Avatar username={p.username} avatarUrl={p.userProfilePic} size={44} />
      <span class="chat-row-text">
        <span class="chat-row-name">
          <b class="truncate">{p.username}</b>
          <FacultyTag name={p.faculty} />
        </span>
        <span class="truncate">{p.name}</span>
      </span>
    </button>
  {/each}
{/if}
