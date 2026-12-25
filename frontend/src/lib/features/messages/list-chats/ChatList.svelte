<script lang="ts">
  import { roomName } from '#lib/features/messages/chatText.ts';
  import Empty from '#lib/ui/state/Empty.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { useChatRooms } from './useChatRooms.svelte.ts';
  import { useInfiniteScroll } from '#lib/ui/list/useInfiniteScroll.svelte.ts';
  import { useDebouncedValue } from '#lib/platform/lists/debounced.svelte.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import PeopleFound from './PeopleFound.svelte';
  import RoomRow from './RoomRow.svelte';
  import RowsLoading from './RowsLoading.svelte';

  let { openId, onNew }: { openId: number | null; onNew: () => void } = $props();
  const chatRoomsResult = useChatRooms();
  const { data: rooms, isError, refetch, hasNextPage, isFetchingNextPage, isFetchNextPageError, fetchNextPage } =
    $derived(chatRoomsResult);
  let text = $state('');
  const words = $derived(text.trim());
  const slowWords = useDebouncedValue(
    () => words,
    () => 200,
  );
  const more = useInfiniteScroll(() => ({
    enabled: !!rooms && !words,
    isFetchNextPageError,
    hasNextPage,
    isFetchingNextPage,
    onLoadMore: fetchNextPage,
  }));
  // shortcut: searches the groups that are loaded, add a search on the server when people have more than 30 chats.
  const shown = $derived(
    words
      ? (rooms ?? []).filter((r) =>
          [roomName(r), r.other_user?.name].some((name) => name?.toLowerCase().includes(words.toLowerCase())),
        )
      : (rooms ?? []),
  );
</script>

{#if !rooms}
  {#if isError}
    <Empty icon="AlertTriangle" title="Couldn't load messages">
      <button type="button" class="button is-solid" onclick={() => void refetch()}> Try again</button>
    </Empty>
  {:else}
    <RowsLoading />
  {/if}
{:else}
  <label class="search-field">
    <Icon name="Search" size={18} />
    <input
      type="search"
      aria-label="Search people or conversations"
      placeholder="Search people or conversations"
      value={text}
      oninput={(e) => (text = e.currentTarget.value)}
    />
  </label>
  <nav aria-label="Conversations">
    {#each shown as room (room.room_id)}
      <RoomRow {room} {openId} myId={auth.user?.id} />
    {/each}
  </nav>
  {#if words && slowWords.current}
    <PeopleFound words={slowWords.current} rooms={shown} {openId} />
  {/if}
  {#if !words && rooms.length === 0}
    <Empty icon="MessageSquare" title="No messages yet" text="Start with someone you follow.">
      <button type="button" class="button is-solid" onclick={onNew}> New message</button>
    </Empty>
  {/if}
  <div {@attach more}></div>
  {#if isFetchingNextPage}
    <RowsLoading />
  {:else if isFetchNextPageError}
    <p role="alert" class="list-note">
      Couldn't load more.
      <button type="button" class="link" onclick={() => void fetchNextPage()}>Try again</button>
    </p>
  {/if}
{/if}
