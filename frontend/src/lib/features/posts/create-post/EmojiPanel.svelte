<script lang="ts">
  // From our own files: without this the picker asks another website for its emoji.
  import dataSource from 'emoji-picker-element-data/en/emojibase/data.json?url';
  import GifPicker from '#lib/features/posts/add-gif/GifPicker.svelte';
  import { hasGifs } from '#lib/features/posts/add-gif/gifs.ts';

  interface EmojiPanelProps {
    onEmoji: (emoji: string) => void;
    onGif?: (url: string) => void;
  }
  /** Emoji and GIFs in one panel. */
  let { onEmoji, onGif }: EmojiPanelProps = $props();
  let showGifs = $state(false);
</script>

<div class="emoji-panel">
  {#if onGif && hasGifs}
    <div class="tabs is-small">
      <button type="button" aria-pressed={!showGifs} onclick={() => (showGifs = false)}>Emoji</button>
      <button type="button" aria-pressed={showGifs} onclick={() => (showGifs = true)}>GIF</button>
    </div>
  {/if}
  {#if showGifs && onGif}
    <GifPicker onSelect={onGif} />
  {:else}
    <!-- Loaded on the first use: the picker would be in the first load of every page. -->
    {#await import('emoji-picker-element')}
      <div class="bone" style:height="320px"></div>
    {:then}
      <emoji-picker
        data-source={dataSource}
        onemoji-click={(e: CustomEvent<{ unicode: string }>) => onEmoji(e.detail.unicode)}
      ></emoji-picker>
    {/await}
  {/if}
</div>

<style>
  emoji-picker {
    width: 100%;
    height: 320px;
    --emoji-size: 24px;
    --background: var(--raise);
    --border-color: var(--line);
    --border-radius: 8px;
    --skintone-border-radius: 8px;
    --input-border-radius: 8px;
    --input-border-color: var(--ctl);
    --input-font-color: var(--text);
    --input-placeholder-color: var(--ter);
    --category-font-color: var(--ter);
    --button-hover-background: var(--hover);
    --button-active-background: var(--hover);
    --indicator-color: var(--link);
    --outline-color: var(--link);
  }
</style>
