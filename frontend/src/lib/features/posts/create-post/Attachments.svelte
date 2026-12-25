<script lang="ts">
  import type { Snippet } from 'svelte';
  import AttachmentTile from './AttachmentTile.svelte';
  import type { Attachment } from './parts.ts';

  interface AttachmentsProps {
    files: Attachment[];
    onRemove: (id: string) => void;
    /** Photos that are already in the post, when it is being edited. */
    children?: Snippet;
  }
  let { files, onRemove, children }: AttachmentsProps = $props();
  const good = $derived(files.filter((f) => !f.problem));
  const bad = $derived(files.filter((f) => f.problem));
</script>

<div class="attachments">
  {@render children?.()}
  {#each good as { id, url, isVideo }, i (id)}
    <AttachmentTile {url} {isVideo} name={`${isVideo ? 'video' : 'photo'} ${i + 1}`} onRemove={() => onRemove(id)} />
  {/each}
</div>
{#each bad as { id, file, problem } (id)}
  <div class="attachment-problem">
    <div>
      <p class="truncate">{file.name}</p>
      <p role="alert" class="error-text">
        {problem}
      </p>
    </div>
    <button type="button" class="button is-small" onclick={() => onRemove(id)}> Remove</button>
  </div>
{/each}
