<script lang="ts">
  import { createInfiniteQuery } from '@tanstack/svelte-query';
  import Icon from '#lib/components/ui/Icon.svelte';
  import { loadGifs, mediaUrl } from '#lib/services/gifs.ts';

  interface GifPickerProps {
    onSelect: (gifUrl: string) => void;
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
    queryFn: ({ pageParam }) => loadGifs(query, pageParam),
    initialPageParam: 1,
    getNextPageParam: (last) => (last.data?.has_next ? (last.data.current_page ?? 0) + 1 : undefined),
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
      (page.data?.data ?? []).flatMap((gif) => {
        const url = mediaUrl(gif);
        return url ? [{ url, title: gif.title || 'GIF', key: gif.slug ?? url }] : [];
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
      placeholder="Search GIFs"
      oninput={(e) => (typed = e.currentTarget.value)}
      // Enter would send the post that this sits in.
      onkeydown={(e) => e.key === 'Enter' && e.preventDefault()}
    />
  </label>
  <div class="gif-list">
    <ul>
      {#each gifs as { url, title, key }, i (`${key}-${i}`)}
        <li>
          <button type="button" aria-label={`Add ${title}`} onclick={() => onSelect(url)}>
            <img src={url} alt="" loading="lazy" width={160} height={120} />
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
