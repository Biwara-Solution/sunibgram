<script lang="ts">
  import { createInfiniteQuery } from '@tanstack/svelte-query';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { loadGifs, pictureOf, type ChooseGif } from './gifs.ts';

  interface GifPickerProps {
    onSelect: ChooseGif;
  }
  let { onSelect }: GifPickerProps = $props();
  let typed = $state('');
  let query = $state('');
  let edge = $state<HTMLDivElement>();
  $effect(() => {
    const words = typed.trim();
    const wait = setTimeout(() => (query = words), 350);
    return () => clearTimeout(wait);
  });
  const infiniteQueryResult = createInfiniteQuery(() => ({
    queryKey: ['klipy', query],
    queryFn: ({ pageParam }) => loadGifs(auth.token ?? '', query, pageParam),
    initialPageParam: 1,
    getNextPageParam: (last, _all, page) => (last.has_next ? page + 1 : undefined),
    refetchOnWindowFocus: false,
    retry: false,
    // Switching between Emoji and GIF mounts this again, and every student shares one KLIPY key.
    staleTime: 10 * 60_000,
  }));
  const { data, isPending, isError, isFetching, hasNextPage, fetchNextPage, refetch } = $derived(infiniteQueryResult);
  const pages = $derived(data?.pages.length ?? 0);
  $effect(() => {
    void pages; // a new page that leaves the end in view asks again
    if (!edge || !hasNextPage || isError) return;
    const observer = new IntersectionObserver(
      ([entry]) => entry.isIntersecting && void fetchNextPage({ cancelRefetch: false }),
      { rootMargin: '300px' },
    );
    observer.observe(edge);
    return () => observer.disconnect();
  });
  const gifs = $derived(
    (data?.pages ?? []).flatMap((page) =>
      page.data.flatMap((gif) => {
        const picture = pictureOf(gif);
        return picture ? [{ picture, title: gif.title || 'GIF', key: gif.slug ?? picture.url }] : [];
      }),
    ),
  );
</script>

<div class="gif-picker">
  <label class="search-field">
    <Icon name="Search" size={18} />
    <input
      value={typed}
      aria-label="Search GIFs"
      placeholder="Search KLIPY"
      oninput={(e) => (typed = e.currentTarget.value)}
      // Enter would send the post that this sits in.
      onkeydown={(e) => e.key === 'Enter' && e.preventDefault()}
    />
  </label>
  <div class="gif-list">
    <ul>
      {#each gifs as { picture, title, key }, i (`${key}-${i}`)}
        <li>
          <button type="button" aria-label={`Add ${title}`} onclick={() => onSelect(picture)}>
            <img src={picture.url} alt="" loading="lazy" width={160} height={120} />
          </button>
        </li>
      {/each}
    </ul>
    {#if isError}
      <p role="alert">
        Couldn't load GIFs.
        <button type="button" class="link" onclick={() => void refetch()}> Try again</button>
      </p>
    {:else if isPending || isFetching}
      <p role="status">Loading GIFs</p>
    {:else if gifs.length === 0}
      <p>No GIFs found</p>
    {/if}
    <div bind:this={edge}></div>
  </div>
  <p class="gif-source">GIFs from KLIPY</p>
</div>
