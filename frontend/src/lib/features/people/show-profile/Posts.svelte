<script lang="ts" module>
  import { page } from '$app/state';
  import type { UserProfile } from '#lib/features/people/profile.ts';
  import List from './List.svelte';
  import Media from './Media.svelte';

  const TABS = [
    ['threads', 'Posts'],
    ['replies', 'Replies'],
    ['media', 'Media'],
    ['reposts', 'Reposts'],
  ] as const;
</script>

<script lang="ts">
  let { user, isOwn }: { user: UserProfile; isOwn?: boolean } = $props();
  const asked = $derived(page.url.searchParams.get('tab'));
  const tab = $derived(TABS.find(([id]) => id === asked)?.[0] ?? 'threads');
  const path = $derived(isOwn ? '/profile' : `/profile/${user.id}`);
</script>

<nav class="tabs" aria-label={`Posts by ${user.username}`}>
  {#each TABS as [id, label] (id)}
    <a
      data-sveltekit-replacestate
      data-sveltekit-noscroll
      href={id === 'threads' ? path : `${path}?tab=${id}`}
      aria-current={tab === id ? 'page' : undefined}
    >
      {label}
    </a>
  {/each}
</nav>
{#if tab === 'media'}
  <Media {user} {isOwn} />
{:else}
  {#key tab}
    <List list={tab} {user} {isOwn} />
  {/key}
{/if}
