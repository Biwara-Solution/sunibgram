<script lang="ts">
  import { toast } from 'svelte-sonner';
  import { goto } from '$app/navigation';
  import Avatar from '#lib/components/shared/Avatar.svelte';
  import FacultyTag from '#lib/components/shared/FacultyTag.svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import { errorText } from '#lib/errorText.ts';
  import { useCreatePrivateRoom } from '#lib/hooks/chat/useCreateChatRoom.svelte.ts';
  import { usePeopleHints } from '#lib/hooks/useSearch.svelte.ts';
  import { offWhile } from '#lib/offWhile.ts';
  import type { ChatRoom } from '#lib/services/chat.ts';
  import { auth } from '#lib/stores/auth.svelte.ts';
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
          onError: (error) => toast.error(errorText(error, "Couldn't open the conversation.")),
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
