<script lang="ts" module>
  import { page } from '$app/state';
  import CommunityEventsTab from '#lib/features/community-events/list-events/CommunityEventsTab.svelte';
  import { useJoinRequests } from '#lib/features/communities/answer-request/useJoinRequests.svelte.ts';
  import type { Community } from '#lib/features/communities/community.ts';
  import About from './About.svelte';
  import Media from './Media.svelte';
  import Posts from './Posts.svelte';
  import Requests from '#lib/features/communities/answer-request/Requests.svelte';

  const TABS = { top: 'Top', newest: 'Newest', events: 'Events', media: 'Media', about: 'About', requests: 'Requests' };
</script>

<script lang="ts">
  type Tab = keyof typeof TABS;
  let { community }: { community: Community } = $props();
  const { community_id: id, name, role, visibility } = $derived(community);
  const isAdmin = $derived(role === 'ADMIN');
  const hasRequests = $derived(isAdmin && visibility === 'PRIVATE');
  const joinRequests = useJoinRequests(
    () => id,
    () => hasRequests,
  );
  const requests = $derived(joinRequests.data?.length ?? 0);
  const tabs = $derived((Object.keys(TABS) as Tab[]).filter((tab) => tab !== 'requests' || hasRequests));
  const asked = $derived(page.url.searchParams.get('tab'));
  const tab = $derived(tabs.find((other) => other === asked) ?? 'top');
</script>

<nav class="tabs" aria-label={name}>
  {#each tabs as other (other)}
    <a
      data-sveltekit-replacestate
      data-sveltekit-noscroll
      href={other === 'top' ? `/communities/${id}` : `/communities/${id}?tab=${other}`}
      aria-current={tab === other ? 'page' : undefined}
    >
      {TABS[other]}
      {#if other === 'requests' && requests > 0}
        <span class="count-badge">{requests}</span>
      {/if}
    </a>
  {/each}
</nav>
{#if tab === 'top' || tab === 'newest'}
  {#key tab}
    <Posts {community} sort={tab === 'top' ? 'top' : 'latest'} />
  {/key}
{/if}
{#if tab === 'events'}
  <CommunityEventsTab {community} {isAdmin} />
{/if}
{#if tab === 'media'}
  <Media {id} />
{/if}
{#if tab === 'about'}
  <About {community} />
{/if}
{#if tab === 'requests'}
  <Requests {id} />
{/if}
