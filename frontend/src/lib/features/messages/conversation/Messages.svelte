<script lang="ts" module>
  import { clock, dayText } from '#lib/features/messages/chatText.ts';
  import Empty from '#lib/ui/state/Empty.svelte';
  import type { useChatMessages } from './useChatMessages.svelte.ts';
  import { useInfiniteScroll } from '#lib/ui/list/useInfiniteScroll.svelte.ts';
  import type { ChatMessage } from '#lib/features/messages/room.ts';
  import type { OutgoingMessage } from '#lib/features/messages/send-message/api.ts';
  import { parseTime } from '#lib/platform/time/time.ts';
  import Message from './Message.svelte';
  import Typing from './Typing.svelte';
  import type { MessageAction } from './message.ts';

  /** "Read 14:30" for two people. In a group it only says when everyone has read it. */
  function readText(message: ChatMessage, isGroup: boolean, readUpTo: number, readAt?: string): string {
    if (message.chat_id > readUpTo) return 'Sent';
    if (isGroup) return 'Read by everyone';
    const when = readAt && readAt >= message.created_at ? parseTime(readAt) : undefined;
    if (!when) return 'Read';
    const day = dayText(when);
    return day === 'Today' ? `Read ${clock(when)}` : `Read ${day === 'Yesterday' ? 'yesterday' : day}`;
  }
</script>

<script lang="ts">
  interface MessagesProps {
    query: ReturnType<typeof useChatMessages>;
    /** Newest first. */
    outgoing: OutgoingMessage[];
    myId: number;
    isGroup: boolean;
    /** The names of the people in the conversation. */
    names: Map<number, string>;
    roomId: number;
    closed: boolean;
    onAction: (action: MessageAction, message: ChatMessage) => void;
    onReact: (message: ChatMessage, emoji: string) => void;
    onSendAgain: (message: OutgoingMessage) => void;
    onDiscard: (message: OutgoingMessage) => void;
  }
  let {
    query,
    outgoing,
    myId,
    isGroup,
    names,
    roomId,
    closed,
    onAction,
    onReact,
    onSendAgain,
    onDiscard,
  }: MessagesProps = $props();
  let box = $state<HTMLDivElement>();
  const { data, isError, isPending, hasNextPage, isFetchingNextPage, isFetchNextPageError, fetchNextPage, refetch } =
    $derived(query);
  const older = useInfiniteScroll(() => ({
    enabled: !!data,
    isFetchNextPageError,
    hasNextPage,
    isFetchingNextPage,
    onLoadMore: fetchNextPage,
    root: box,
  }));
  const saved = $derived(data?.pages.flatMap((page) => page.data) ?? []);
  const loaded = $derived(new Set(saved.map((m) => m.chat_id)));
  const readUpTo = $derived(data?.pages[0].meta.read_up_to ?? 0);
  const readAt = $derived(data?.pages[0].meta.read_at);
  const all: (ChatMessage | OutgoingMessage)[] = $derived([...outgoing, ...saved].reverse());
  const myNewest = $derived(
    outgoing.length > 0 ? undefined : saved.find((m) => m.sender.id === myId && !m.deleted_at)?.chat_id,
  );
  // Text, so a message that did not change does not draw again.
  const statusOf = (m: ChatMessage) => {
    if (m.deleted_at) return undefined;
    const read = m.chat_id === myNewest && readText(m, isGroup, readUpTo, readAt);
    return (m.is_edited ? (read ? `Edited, ${read.toLowerCase()}` : 'Edited') : read) || undefined;
  };
</script>

{#snippet sending(m: OutgoingMessage)}
  {#if m.problem}
    <p role="alert" class="message-status">
      <b>{m.problem}</b>
      <button type="button" onclick={() => onSendAgain(m)}> Send again</button>
      <button type="button" onclick={() => onDiscard(m)}> Delete</button>
    </p>
  {:else}
    <p class="message-status">Sending</p>
  {/if}
{/snippet}

{#if isPending}
  <div role="status" aria-label="Loading messages" class="messages-loading">
    {#each [46, 30, 62, 38, 24] as width, i (width)}
      <span class="bone" style:width={`${width}%`} style:align-self={i % 2 ? 'flex-end' : undefined}></span>
    {/each}
  </div>
{:else if isError && !data}
  <div class="messages-middle">
    <Empty icon="AlertTriangle" title="Couldn't load messages">
      <button type="button" class="button is-solid" onclick={() => void refetch()}> Try again</button>
    </Empty>
  </div>
{:else}
  <!-- Turned around, the box starts at the newest message and stays put when older ones load above. -->
  <div bind:this={box} class="messages-scroll">
    <div role="log" aria-label="Messages">
      <div {@attach older}></div>
      {#if isFetchNextPageError}
        <p class="messages-day">
          Couldn't load older messages.
          <button type="button" class="link" onclick={() => void fetchNextPage()}> Try again</button>
        </p>
      {/if}
      {#if all.length === 0}
        <p class="messages-day">
          {isGroup
            ? 'No messages yet. Everyone in the group sees what you write.'
            : 'No messages yet. Write the first one.'}
        </p>
      {/if}
      {#each all as m, i (m.chat_id)}
        {const before = $derived(all[i - 1])}
        {const day = $derived(dayText(parseTime(m.created_at)))}
        {const newDay = $derived(!before || dayText(parseTime(before.created_at)) !== day)}
        {const mine = $derived(m.sender.id === myId)}
        {const first = $derived(newDay || before.sender.id !== m.sender.id)}
        {#if newDay}
          <p class="messages-day">{day}</p>
        {/if}
        <Message
          message={m}
          {mine}
          {first}
          named={isGroup && !mine && first}
          canJump={!!m.reply_to && loaded.has(m.reply_to.chat_id)}
          {closed}
          {myId}
          {names}
          status={'files' in m ? undefined : statusOf(m)}
          {onAction}
          {onReact}
        >
          {#if 'files' in m}
            {@render sending(m)}
          {/if}
        </Message>
      {/each}
      <Typing {roomId} {myId} {names} />
    </div>
  </div>
{/if}
