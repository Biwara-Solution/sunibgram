<script lang="ts">
  import { toast } from 'svelte-sonner';
  import Avatar from '#lib/components/shared/Avatar.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import Modal from '#lib/components/ui/Modal.svelte';
  import { useChatRooms } from '#lib/hooks/chat/useChatRooms.svelte.ts';
  import { useSearchShareUsers } from '#lib/hooks/useSearchShareUsers.svelte.ts';
  import { useCopyLink, useShareViaChat } from '#lib/hooks/useShareThread.svelte.ts';
  import { offWhile } from '#lib/offWhile.ts';
  import type { ShareUser } from '#lib/services/share.ts';

  /** The server takes no more in one go. */
  const MAX_PEOPLE = 20;

  /** Starts with the people the reader talks to, because a post usually goes to one of them. */
  let { postId, onClose }: { postId: number; onClose: () => void } = $props();
  let query = $state('');
  let chosen = $state.raw<ShareUser[]>([]);
  const chatRoomsResult = useChatRooms();
  const { data: rooms, isLoading: roomsLoading, isError: roomsFailed, refetch: loadRooms } = $derived(chatRoomsResult);
  const search = useSearchShareUsers(() => query);
  const send = useShareViaChat();
  const copyLink = useCopyLink(() => postId);
  const searching = $derived(query.trim().length > 0);
  const people = $derived(searching ? (search.data ?? []) : (rooms ?? []).flatMap((room) => room.other_user ?? []));
  const shown = $derived([...chosen, ...people.filter((p) => !chosen.some((c) => c.user_id === p.user_id))]);
  const loading = $derived(searching ? search.isLoading : roomsLoading);
  const failed = $derived(searching ? search.isError : roomsFailed && !rooms);
  const full = $derived(chosen.length >= MAX_PEOPLE);
  const toggle = (person: ShareUser) => {
    if (chosen.some((p) => p.user_id === person.user_id)) chosen = chosen.filter((p) => p.user_id !== person.user_id);
    else if (!full) chosen = [...chosen, person];
  };
</script>

<Modal title="Send to" width={460} {onClose}>
  {#snippet footer()}
    <button
      type="button"
      class="button"
      onclick={() => {
        onClose();
        void copyLink();
      }}
    >
      <Icon name="Link2" size={18} /> Copy link
    </button>
    <button
      type="button"
      class="button is-solid"
      style:margin-left="auto"
      {...offWhile(chosen.length === 0 || send.isPending)}
      onclick={() =>
        send.mutate(
          { threadId: postId, userIds: chosen.map((p) => p.user_id) },
          {
            onSuccess: () => {
              toast('Sent');
              onClose();
            },
          },
        )}
    >
      Send
    </button>
  {/snippet}
  <div style:padding="16px">
    <label class="search-field">
      <Icon name="Search" size={19} />
      <input
        type="search"
        aria-label="Search people"
        placeholder="Search people"
        value={query}
        oninput={(e) => (query = e.currentTarget.value)}
      />
    </label>
    {#if full}
      <p role="status" class="part-note">
        You can send to {MAX_PEOPLE} people at a time.
      </p>
    {/if}
    {#if send.isError}
      <p role="alert" class="error-text">Couldn't send the post. Try again.</p>
    {/if}
    <div class="send-to">
      {#each shown as person (person.user_id)}
        {const on = $derived(chosen.some((p) => p.user_id === person.user_id))}
        <button
          type="button"
          aria-pressed={on}
          onclick={() => toggle(person)}
        >
          <span style:position="relative">
            <Avatar username={person.username} avatarUrl={person.avatar_url} size={56} />
            {#if on}
              <span class="send-to-check">
                <Icon name="Check" size={14} stroke-width={3} />
              </span>
            {/if}
          </span>
          <span class="truncate" style:max-width="100%">
            {person.username}
          </span>
        </button>
      {/each}
    </div>
    {#if failed}
      <p role="alert" class="error-text">
        Couldn't load people.
        <button type="button" class="link" onclick={() => void (searching ? search.refetch() : loadRooms())}>
          Try again
        </button>
      </p>
    {/if}
    {#if !failed && shown.length === 0}
      <p style:padding="20px 0" style:text-align="center" style:color="var(--sec)">
        {loading ? 'Loading people' : searching ? 'No one with that name' : 'Search for someone to send this to'}
      </p>
    {/if}
  </div>
</Modal>
