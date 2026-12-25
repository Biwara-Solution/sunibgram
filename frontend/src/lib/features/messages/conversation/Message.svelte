<script lang="ts" module>
  import type { Snippet } from 'svelte';
  import { toast } from 'svelte-sonner';
  import { clock } from '#lib/features/messages/chatText.ts';
  import MentionText from '#lib/features/people/mention/MentionText.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Menu from '#lib/ui/menu/Menu.svelte';
  import MenuItem from '#lib/ui/menu/MenuItem.svelte';
  import type { ChatMessage } from '#lib/features/messages/room.ts';
  import { nameOf } from '#lib/ui/text/names.ts';
  import { parseTime } from '#lib/platform/time/time.ts';
  import Photos from './Photos.svelte';
  import SharedPost from './SharedPost.svelte';
  import VoiceNote from '#lib/features/messages/voice-note/VoiceNote.svelte';
  import { type MessageAction, quoteText } from './message.ts';

  function whoReacted(ids: number[], myId: number, names: Map<number, string>): string {
    const others = ids.filter((id) => id !== myId).map((id) => names.get(id) ?? 'Someone who left');
    const [first, ...rest] = ids.includes(myId) ? ['You', ...others] : others;
    if (rest.length === 0) return first;
    return rest.length === 1 ? `${first} and ${rest[0]}` : `${first} and ${rest.length} others`;
  }
</script>

<script lang="ts">
  interface MessageProps {
    message: ChatMessage;
    mine: boolean;
    /** The first of several from the same person. */
    first: boolean;
    /** Shows who wrote it, in a group. */
    named: boolean;
    /** The message that this one answers is on screen. */
    canJump: boolean;
    /** Nobody can write here, for example after a block. */
    closed: boolean;
    myId: number;
    names: Map<number, string>;
    /** Whether it was edited and read. */
    status?: string;
    /** Under a message that is on its way. */
    children?: Snippet;
    onAction: (action: MessageAction, message: ChatMessage) => void;
    onReact: (message: ChatMessage, emoji: string) => void;
  }
  /** One message with its menu. On a phone the menu opens when the message is held. */
  let { message, mine, first, named, canJump, closed, myId, names, status, children, onAction, onReact }: MessageProps =
    $props();
  let row: HTMLDivElement;
  let hold: ReturnType<typeof setTimeout> | undefined;
  const {
    chat_id: id,
    sender,
    message: text,
    reply_to: quote,
    gif_url: gif,
    shared_thread: post,
    media,
  } = $derived(message);
  const deleted = $derived(!!message.deleted_at);
  const waiting = $derived(id < 0);
  const images: { url: string; small_url?: string }[] = $derived([
    ...media.filter((m) => m.media_type.startsWith('image/')),
    ...(gif ? [{ url: gif }] : []),
  ]);
  const time = $derived(clock(parseTime(message.created_at)));
  const jump = () => {
    const target = document.getElementById(`message-${quote!.chat_id}`);
    target?.scrollIntoView({ block: 'center' });
    target?.animate([{ background: 'var(--hover)' }, { background: 'transparent' }], 1600);
  };
  const letGo = () => clearTimeout(hold);
  const quoteLine = $derived(quote && `${nameOf(quote.sender.username)}: ${quoteText(quote)}`);
  const files = $derived(media.filter((m) => !m.media_type.startsWith('image/')));
  const hasBubble = $derived(
    deleted || !!quote || !!text || !!post || files.some((m) => m.media_type.startsWith('audio/')),
  );
</script>

<div
  bind:this={row}
  id={`message-${id}`}
  class={`message${mine ? ' is-mine' : ''}${first ? ' is-first' : ''}`}
  title={time}
>
  {#if named}
    <p class="message-name">{nameOf(sender.username)}</p>
  {/if}
  <div class="message-row">
    <!-- A long press on a phone opens the menu that has a button of its own. -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="message-body"
      onpointerdown={(e) => {
        letGo();
        if (e.pointerType !== 'touch') return;
        hold = setTimeout(() => row.querySelector<HTMLButtonElement>('[aria-haspopup=menu]')?.click(), 450);
      }}
      onpointerup={letGo}
      onpointercancel={letGo}
      onpointermove={letGo}
    >
      {#if images.length > 0}
        <Photos {images} sender={nameOf(sender.username)} />
      {/if}
      {#each files.filter((m) => m.media_type.startsWith('video/')) as m (m.media_id)}
        <!-- svelte-ignore a11y_media_has_caption -->
        <video src={m.url} controls playsinline preload="metadata" width={240} height={160}></video>
      {/each}
      {#if hasBubble}
        <div class="bubble">
          {#if quoteLine}
            {#if canJump}
              <button type="button" class="bubble-quote truncate" onclick={jump}>
                {quoteLine}
              </button>
            {:else}
              <p class="bubble-quote truncate">{quoteLine}</p>
            {/if}
          {/if}
          {#each files.filter((m) => m.media_type.startsWith('audio/')) as m (m.media_id)}
            <VoiceNote url={m.url} />
          {/each}
          {#if post}
            <SharedPost {post} />
          {/if}
          {#if deleted}
            <p class="is-gone">Message deleted</p>
          {:else if text}
            <p><MentionText {text} /></p>
          {/if}
        </div>
      {/if}
    </div>
    {#if !deleted && !waiting}
      <Menu label="Message" align={mine ? 'end' : 'start'} class="message-menu">
        {#snippet trigger(props)}
          <button {...props} class="icon-button" aria-label={`Options for the message from ${time}`}>
            <Icon name="MoreHorizontal" size={19} />
          </button>
        {/snippet}
        <p class="menu-note">{time}</p>
        {#if !closed}
          <MenuItem icon="Reply" onSelect={() => onAction('reply', message)}>Reply</MenuItem>
          <MenuItem icon="Heart" onSelect={() => onAction('react', message)}>React</MenuItem>
        {/if}
        {#if text}
          <MenuItem
            icon="Copy"
            onSelect={() =>
              navigator.clipboard.writeText(text).then(
                () => toast('Copied'),
                () => toast.error("Couldn't copy the text."),
              )}
          >
            Copy text
          </MenuItem>
        {/if}
        {#if mine && text && !closed}
          <MenuItem icon="Pencil" onSelect={() => onAction('edit', message)}>Edit</MenuItem>
        {/if}
        {#if mine}
          <hr />
          <MenuItem danger icon="Trash2" onSelect={() => onAction('delete', message)}>Delete for everyone</MenuItem>
        {/if}
      </Menu>
    {/if}
  </div>
  {#if !deleted && !!message.reactions?.length}
    <p class="message-reactions">
      {#each message.reactions as { emoji, user_ids } (emoji)}
        {const on = $derived(user_ids.includes(myId))}{const who = $derived(whoReacted(user_ids, myId, names))}<button
          type="button"
          aria-pressed={on}
          disabled={closed}
          title={on ? 'Take your reaction back' : 'React the same'}
          onclick={() => onReact(message, emoji)}
        >
          {emoji}
          {who}
        </button>
      {/each}
    </p>
  {/if}
  {#if status}
    <p class="message-status">{status}</p>
  {/if}
  {@render children?.()}
</div>
