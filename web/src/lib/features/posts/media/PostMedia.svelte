<script lang="ts" module>
  import { photoSizes } from '#lib/platform/photos/photo.ts';
  import type { ThreadMediaResponse } from '#lib/features/posts/post.ts';
  import FeedVideo from './FeedVideo.svelte';
  import { isVideo } from './postMedia.ts';

  const TALLEST = 430;
</script>

<script lang="ts">
  interface PostMediaProps {
    media: ThreadMediaResponse[];
    author: string;
    /** Loads at once, because it is on the first screen. */
    first?: boolean;
    onOpen?: (index: number) => void;
  }
  /** One photo keeps its shape. The space is there before the file, so nothing jumps. */
  let { media, author, first, onOpen }: PostMediaProps = $props();
  const only = $derived(media.length === 1 ? media[0] : undefined);
  const shape = $derived(only?.width && only.height ? only.width / only.height : 4 / 3);
  // The text column is 530 px wide. Several photos lie two next to each other.
  const sizes = (i: number) => {
    if (only) return `(max-width: 639px) 85vw, ${Math.min(530, only.width || Infinity, Math.round(TALLEST * shape))}px`;
    return media.length === 3 && i === 0 ? '(max-width: 639px) 85vw, 530px' : '(max-width: 639px) 43vw, 265px';
  };
</script>

{#if media.length > 0}
  <div
    class="post-media"
    data-count={Math.min(media.length, 4)}
    style:aspect-ratio={only && shape}
    style:max-width={only && `${Math.min(only.width || Infinity, TALLEST * shape)}px`}
  >
    {#each media as item, i (item.media_id)}
      {#if isVideo(item.url)}
        <FeedVideo url={item.url} />
      {:else}
        <button
          type="button"
          disabled={!onOpen}
          aria-label={`Open photo ${media.length > 1 ? `${i + 1} of ${media.length} ` : ''}by ${author}`}
          onclick={() => onOpen?.(i)}
        >
          <img
            src={item.url}
            srcset={photoSizes(item.url, item.width)}
            sizes={sizes(i)}
            alt=""
            width={item.width || undefined}
            height={item.height || undefined}
            loading={first ? 'eager' : 'lazy'}
            fetchpriority={first && i === 0 ? 'high' : undefined}
            decoding="async"
          />
        </button>
      {/if}
    {/each}
  </div>
{/if}
