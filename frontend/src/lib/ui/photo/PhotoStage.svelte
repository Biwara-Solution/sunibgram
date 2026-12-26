<script lang="ts" module>
  export interface StagePhoto {
    url: string;
    alt: string;
    isVideo?: boolean;
    width?: number;
    height?: number;
  }
</script>

<script lang="ts">
  import { untrack, type Snippet } from 'svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';

  interface Props {
    photos: StagePhoto[];
    start: number;
    onClose: () => void;
    children?: Snippet;
  }
  /** The black part of a photo viewer. It belongs in a DialogShell with the class "viewer". */
  let { photos, start, onClose, children }: Props = $props();
  let at = $state(untrack(() => start));
  const photo = $derived(photos[at]);
  const go = (step: number) => (at = Math.min(photos.length - 1, Math.max(0, at + step)));
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="viewer-stage"
  onkeydown={(e) => {
    // The arrow keys move the video itself.
    if (e.target instanceof HTMLVideoElement) return;
    if (e.key === 'ArrowLeft') go(-1);
    if (e.key === 'ArrowRight') go(1);
  }}
>
  <button type="button" class="icon-button viewer-close" aria-label="Close" onclick={onClose}><Icon name="X" size={24} /></button>
  {#key photo.url}
    {#if photo.isVideo}
      <!-- svelte-ignore a11y_media_has_caption -->
      <video src={photo.url} aria-label={photo.alt} controls playsinline preload="metadata"></video>
    {:else}
      <img src={photo.url} alt={photo.alt} width={photo.width || undefined} height={photo.height || undefined} />
    {/if}
  {/key}
  <!-- Both stay at the ends, so the pressed one keeps the keyboard focus and the arrow keys go on working. -->
  {#if photos.length > 1}
    <button type="button" class="icon-button viewer-prev" aria-label="Previous photo" aria-disabled={at === 0} onclick={() => go(-1)}>
      <Icon name="ChevronLeft" size={24} />
    </button>
    <button
      type="button"
      class="icon-button viewer-next"
      aria-label="Next photo"
      aria-disabled={at === photos.length - 1}
      onclick={() => go(1)}
    >
      <Icon name="ChevronRight" size={24} />
    </button>
  {/if}
  {@render children?.()}
</div>
