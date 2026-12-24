<script lang="ts" module>
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import ActivityList from '#lib/components/activity/ActivityList.svelte';
  import Page from '#lib/components/layout/Page.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import Menu from '#lib/components/ui/Menu.svelte';
  import MenuItem from '#lib/components/ui/MenuItem.svelte';
  import { useActivityVisit, useLikeNotices } from '#lib/hooks/useActivity.svelte.ts';
  import { useUserSettings } from '#lib/hooks/useUserSettings.svelte.ts';
  import type { ActivityFilter } from '#lib/services/notifications.ts';

  const FILTERS: Record<ActivityFilter, string> = {
    follows: 'Follows',
    replies: 'Replies',
    mentions: 'Mentions',
    quotes: 'Quotes',
    reposts: 'Reposts',
    communities: 'Communities',
  };
</script>

<script lang="ts">
  useActivityVisit();
  const asked = $derived(page.url.searchParams.get('filter'));
  const filter = $derived(asked && asked in FILTERS ? (asked as ActivityFilter) : null);
  const settings = useUserSettings();
  const likesAreOff = $derived(settings.data?.like_notices === false);
  const setLikes = useLikeNotices();
  const show = (next: ActivityFilter | null) =>
    goto(next ? `/notifications?filter=${next}` : '/notifications', { replace: true });
</script>

{#snippet filterMenu()}<Menu label="Show" align="start" width={230}>
    {#snippet trigger(props)}
      <button {...props} class="button is-plain is-small" aria-label={`Show: ${filter ? FILTERS[filter] : 'All'}`}>
        {filter ? FILTERS[filter] : 'All'}
        <Icon name="ChevronDown" size={16} />
      </button>
    {/snippet}
    {#each [null, ...Object.keys(FILTERS)] as (ActivityFilter | null)[] as name (name ?? 'all')}
      <MenuItem
        checked={name === filter}
        icon={name === filter ? 'Check' : undefined}
        iconSize={18}
        onSelect={() => show(name)}
      >
        {name ? FILTERS[name] : 'All'}
      </MenuItem>
    {/each}
    {#if likesAreOff}
      <MenuItem onSelect={() => setLikes(true)}>Turn on likes</MenuItem>
    {/if}
  </Menu>{/snippet}

<Page title="Activity" beside={filterMenu}>
  {#key filter}
    <ActivityList {filter}>
      {#snippet showAll()}
        <button type="button" class="button" onclick={() => show(null)}>Show all activity</button>
      {/snippet}
    </ActivityList>
  {/key}
</Page>
