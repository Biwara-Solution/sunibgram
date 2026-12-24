<script lang="ts">
  import { page } from '$app/state';
  import { useFeedLinks } from './useFeedLinks.svelte.ts';
  import NewFeedButton from '#lib/features/feeds/save-feed/NewFeedButton.svelte';

  /** The feeds above the posts, on screens where the left menu has no names. */
  let nav = $state<HTMLElement>();
  const feeds = useFeedLinks();
  const links = $derived([{ href: '/', label: 'For you' }, ...feeds.current]);
  const place = $derived(links.findIndex(({ href }) => href === page.url.pathname));
  // With many feeds the row is wider than the screen.
  $effect(() => {
    void place;
    const current = nav?.querySelector<HTMLElement>('[aria-current]');
    if (current) nav!.scrollLeft = current.offsetLeft - (nav!.offsetWidth - current.offsetWidth) / 2;
  });
</script>

<nav bind:this={nav} aria-label="Feeds" class="feed-links">
  {#each links as { href, label } (href)}
    <a {href} aria-current={page.url.pathname === href ? 'page' : undefined}>
      {label}
    </a>
  {/each}
  <NewFeedButton />
</nav>
