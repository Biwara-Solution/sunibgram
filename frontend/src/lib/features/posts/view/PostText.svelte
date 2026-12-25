<script lang="ts">
  import MentionText from '#lib/features/people/mention/MentionText.svelte';
  import { foundWords } from './postParts.ts';

  /** Six lines, then "Read all". The post page shows everything. */
  let { text, full }: { text: string; full?: boolean } = $props();
  let box = $state<HTMLDivElement>();
  let isCut = $state(false);
  let open = $state(false);
  const found = foundWords();
  const mayBeLong = $derived(!full && (text.length > 180 || text.split('\n').length > 6));
  $effect(() => {
    void text;
    if (mayBeLong && box) isCut = box.scrollHeight > box.clientHeight + 1;
  });
</script>

{#if text.trim()}
  <div bind:this={box} class={['post-text', mayBeLong && !open && 'is-cut']}><MentionText {text} found={found()} /></div>
  {#if isCut && !open}
    <button type="button" class="post-more link" onclick={() => (open = true)}>Read all</button>
  {/if}
{/if}
