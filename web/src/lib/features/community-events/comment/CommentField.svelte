<script lang="ts" module>
  import EmojiPanel from '#lib/features/posts/create-post/EmojiPanel.svelte';
  import MentionField from '#lib/features/posts/create-post/MentionField.svelte';
  import type { MentionFieldHandle } from '#lib/features/posts/create-post/mentionField.ts';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { decodeMentionsForEditing, encodeMentions } from '#lib/features/people/mention/mentions.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';

  const MAX_LENGTH = 2000;
</script>

<script lang="ts">
  import { untrack } from 'svelte';
  import Problem from '#lib/ui/state/Problem.svelte';

  interface CommentFieldProps {
    label: string;
    /** The text to change. */
    start?: string;
    ok: string;
    hint?: string;
    busy: boolean;
    error?: string;
    onSend: (content: string) => void;
    onCancel?: () => void;
  }
  let { label, start = '', ok, hint, busy, error, onSend, onCancel }: CommentFieldProps = $props();
  const { text: before, mentionMap } = untrack(() => decodeMentionsForEditing(start));
  let text = $state(before);
  let showEmoji = $state(false);
  let field = $state<MentionFieldHandle>();
  const content = $derived(encodeMentions(text.trim(), mentionMap));
  const isTooLong = $derived([...content].length > MAX_LENGTH);
</script>

<div>
  <MentionField
    bind:this={field}
    value={text}
    onChange={(value) => (text = value)}
    mentions={mentionMap}
    {label}
    placeholder={onCancel ? undefined : 'Write a comment'}
    autoFocus={!!onCancel}
  />
  <div class="part-tools">
    <button
      type="button"
      class="icon-button"
      aria-label="Add an emoji"
      title="Add an emoji"
      aria-expanded={showEmoji}
      onclick={() => (showEmoji = !showEmoji)}
    >
      <Icon name="Smile" size={21} />
    </button>
    {#if onCancel}
      <button
        type="button"
        class="button is-small"
        style:margin-left="auto"
        style:margin-right="8px"
        {...offWhile(busy)}
        onclick={onCancel}
      >
        Cancel
      </button>
    {/if}
    <button
      type="button"
      class="button is-solid is-small"
      style:margin-left={onCancel ? undefined : 'auto'}
      {...offWhile(!content || content === start || isTooLong || busy)}
      onclick={() => onSend(content)}
    >
      {ok}
    </button>
  </div>
  {#if showEmoji}
    <EmojiPanel onEmoji={(emoji) => field?.insert(emoji)} />
  {/if}
  {#if isTooLong}
    <p role="alert" class="error-text">A comment can have 2,000 characters at most.</p>
  {:else if error}
    <Problem>{error}</Problem>
  {:else if hint}
    <p class="comment-hint">{hint}</p>
  {/if}
</div>
