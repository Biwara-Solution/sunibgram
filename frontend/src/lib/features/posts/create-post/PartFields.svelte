<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import Attachments from './Attachments.svelte';
  import EmojiPanel from './EmojiPanel.svelte';
  import MentionField from './MentionField.svelte';
  import PollFields from './PollFields.svelte';
  import type { MentionFieldHandle } from './mentionField.ts';
  import {
    charsLeft,
    gifFile,
    MAX_FILES,
    newChoice,
    prepareFiles,
    type ChangePart,
    type Part,
    type PartFile,
  } from './parts.ts';

  interface PartFieldsProps {
    part: Part;
    onChange: ChangePart;
    mentions: Map<string, number>;
    label: string;
    placeholder?: string;
    autoFocus?: boolean;
    allowPoll?: boolean;
    /** How many photos the post has already, when it is being edited. */
    keptFiles?: number;
    /** Those photos. */
    kept?: Snippet;
    /** More buttons beside the photo button. */
    tools?: Snippet;
    /** Sits at the end of the row with the tools. */
    end?: Snippet;
  }
  /** The text of one post with its photos, its poll and the buttons that add them. */
  let {
    part,
    onChange,
    mentions,
    label,
    placeholder,
    autoFocus,
    allowPoll,
    keptFiles = 0,
    kept,
    tools,
    end,
  }: PartFieldsProps = $props();
  let field: MentionFieldHandle;
  let input = $state<HTMLInputElement>();
  let showEmoji = $state(false);
  let note = $state('');
  export function insert(text: string) {
    field.insert(text);
  }
  export function focus() {
    field.focus();
  }
  const left = $derived(charsLeft(part.text));
  const preparing = $derived(part.preparing ?? 0);
  const room = $derived(MAX_FILES - keptFiles - part.files.length - preparing);
  /** Files on their way already take their places, and the post waits for them. */
  const attach = async (count: number, load: () => Promise<PartFile[]>) => {
    const count_ = (by: number) => onChange((p) => ({ ...p, preparing: Math.max(0, (p.preparing ?? 0) + by) }));
    count_(count);
    try {
      const files = await load();
      onChange((p) => ({ ...p, files: [...p.files, ...files] }));
    } finally {
      count_(-count);
    }
  };
  const addFiles = async (chosen: File[]) => {
    note = chosen.length > room ? `Up to ${MAX_FILES} photos or videos.` : '';
    if (room <= 0 || chosen.length === 0) return;
    const taken = chosen.slice(0, room);
    await attach(taken.length, () => prepareFiles(taken));
  };
  const addGif = async (url: string) => {
    showEmoji = false;
    note = '';
    try {
      await attach(1, async () => {
        const image = new Image();
        image.src = url;
        await image.decode();
        return [gifFile(url, image.naturalWidth, image.naturalHeight)];
      });
    } catch {
      note = "Couldn't add that GIF.";
    }
  };
</script>

<MentionField
  bind:this={field}
  value={part.text}
  onChange={(text) => onChange((p) => ({ ...p, text }))}
  {mentions}
  {label}
  {placeholder}
  {autoFocus}
/>
{#if part.files.length > 0 || keptFiles > 0}
  <Attachments
    files={part.files}
    onRemove={(id) =>
      onChange((p) => {
        const gone = p.files.find((f) => f.id === id);
        if (gone) URL.revokeObjectURL(gone.url);
        return { ...p, files: p.files.filter((f) => f.id !== id) };
      })}
  >
    {@render kept?.()}
  </Attachments>
{/if}
{#if part.poll}
  <PollFields
    poll={part.poll}
    onChange={(change) => onChange((p) => (p.poll ? { ...p, poll: change(p.poll) } : p))}
    onRemove={() => onChange((p) => ({ ...p, poll: undefined }))}
  />
{/if}
{#if preparing > 0 || note}
  <p role="status" class="part-note">
    {preparing > 0 ? 'Preparing photos' : note}
  </p>
{/if}
<div class="part-tools">
  {#if !part.poll}
    <button
      type="button"
      class="icon-button"
      aria-label="Add photos or video"
      title="Add photos or video"
      {...offWhile(room <= 0)}
      onclick={() => input!.click()}
    >
      <Icon name="ImagePlus" size={21} />
    </button>
    <input
      bind:this={input}
      type="file"
      hidden
      multiple
      accept="image/jpeg,image/png,image/webp,image/gif,video/mp4,video/quicktime"
      onchange={(e) => {
        void addFiles([...(e.currentTarget.files ?? [])]);
        e.currentTarget.value = '';
      }}
    />
  {/if}
  <button
    type="button"
    class="icon-button"
    aria-label="Add a GIF or emoji"
    title="Add a GIF or emoji"
    aria-expanded={showEmoji}
    onclick={() => (showEmoji = !showEmoji)}
  >
    <Icon name="Smile" size={21} />
  </button>
  {#if allowPoll && part.files.length === 0 && preparing === 0 && !part.poll}
    <button
      type="button"
      class="icon-button"
      aria-label="Add a poll"
      title="Add a poll"
      onclick={() => onChange((p) => ({ ...p, poll: { choices: [newChoice(), newChoice()], hours: 24 } }))}
    >
      <Icon name="PollBars" size={21} />
    </button>
  {/if}
  {@render tools?.()}
  <span aria-live="polite" class={left < 0 ? 'part-count error-text' : 'part-count'}>
    {left < 0 ? `${-left} over the limit` : left <= 100 ? left : ''}
  </span>
  {@render end?.()}
</div>
{#if showEmoji}
  <EmojiPanel
    onEmoji={insert}
    onGif={part.poll || room <= 0 ? undefined : (url) => void addGif(url)}
  />
{/if}
