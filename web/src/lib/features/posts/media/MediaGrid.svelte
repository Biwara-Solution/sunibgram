<script lang="ts" module>
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { photoSizes } from '#lib/platform/photos/photo.ts';
  import type { MediaThreadItem } from './mediaGrid.ts';

  const isVideo = (url: string) => /\.(mp4|webm|mov|ogg)$/i.test(url.split('?')[0]);
</script>

<script lang="ts">
  /** The first photo or video of each post. A tap opens the post. */
  let { threads }: { threads: MediaThreadItem[] } = $props();
</script>

<ul class="media-grid">
  {#each threads as { id, media } (id)}
    {const video = $derived(isVideo(media[0].url))}
    <li>
      <a
        href={`/thread/${id}`}
        aria-label={`Open post with ${media.length > 1 ? `${media.length} photos or videos` : video ? 'a video' : 'a photo'}`}
      >
        {#if video}
          <video src={media[0].url} muted playsinline preload="metadata"></video>
        {:else}
          <img
            src={media[0].url}
            srcset={photoSizes(media[0].url)}
            sizes="(max-width: 639px) 33vw, 206px"
            alt=""
            width={206}
            height={206}
            loading="lazy"
          />
        {/if}
        {#if video || media.length > 1}
          <span class="media-grid-mark">
            {#if video}
              <Icon name="Play" size={16} />
            {:else}
              <Icon name="Images" size={16} />
            {/if}
          </span>
        {/if}
      </a>
    </li>
  {/each}
</ul>
