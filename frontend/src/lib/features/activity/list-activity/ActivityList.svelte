<script lang="ts" module>
  import type { Snippet } from 'svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import { useActivity } from './useActivity.svelte.ts';
  import { useInfiniteScroll } from '#lib/ui/list/useInfiniteScroll.svelte.ts';
  import type { ActivityFilter, ActivityItem } from './notifications.ts';
  import { compose } from '#lib/features/posts/create-post/compose.svelte.ts';
  import { parseTime } from '#lib/platform/time/time.ts';
  import ActivityRow from './ActivityRow.svelte';

  const NOTHING: Record<ActivityFilter, [string, string]> = {
    follows: ['No follows', 'New followers show here.'],
    replies: ['No replies', 'Nobody has replied to you yet.'],
    mentions: ['No mentions', 'Nobody has mentioned you yet.'],
    quotes: ['No quotes', 'Nobody has quoted you yet.'],
    reposts: ['No reposts', 'Nobody has reposted you yet.'],
    communities: ['Nothing from communities', 'Join requests and event invites show here.'],
  };

  const DAY = 24 * 60 * 60_000;

   
  function byAge(items: ActivityItem[]): [string, ActivityItem[]][] {
    const midnight = new Date().setHours(0, 0, 0, 0);
    const groups = new Map<string, ActivityItem[]>();
    for (const item of items) {
      const at = parseTime(item.created_at).getTime();
      const name = at >= midnight ? 'Today' : at >= midnight - 6 * DAY ? 'This week' : 'Earlier';
      groups.set(name, [...(groups.get(name) ?? []), item]);
    }
    return [...groups];
  }
   
</script>

<script lang="ts">
  let { filter, showAll }: { filter: ActivityFilter | null; showAll?: Snippet } = $props();
  const activityResult = useActivity(() => filter);
  const { data, isError, refetch, hasNextPage, isFetchingNextPage, isFetchNextPageError, fetchNextPage } =
    $derived(activityResult);
  const edge = useInfiniteScroll(() => ({
    enabled: !isFetchNextPageError,
    hasNextPage,
    isFetchingNextPage,
    onLoadMore: () => void fetchNextPage(),
  }));
  // A row that moved up while the next page loaded is in both pages.
  const items = $derived([
    ...new Map(data?.pages.flatMap((page) => page.data).map((item) => [item.id, item])).values(),
  ]);
</script>

{#snippet loading()}
  <div role="status" aria-label="Loading activity">
    {#each ['70%', '55%', '64%', '48%', '60%', '52%'] as width (width)}
      <div class="activity-row">
        <span class="bone" style:width="40px" style:height="40px" style:border-radius="50%"></span>
        <span style:display="grid" style:gap="8px" style:padding-top="4px">
          <span class="bone" style:width style:height="14px"></span>
          <span class="bone" style:width="45%" style:height="14px"></span>
        </span>
      </div>
    {/each}
  </div>
{/snippet}

{#if !data}
  {#if !isError}
    {@render loading()}
  {:else}
    <Empty icon="AlertTriangle" title="Couldn't load activity">
      <button type="button" class="button is-solid" onclick={() => void refetch()}>Try again</button>
    </Empty>
  {/if}
{:else if items.length === 0 && !hasNextPage}
  {#if filter}
    <Empty title={NOTHING[filter][0]} text={NOTHING[filter][1]}>
      {@render showAll?.()}
    </Empty>
  {:else}
    <Empty icon="Bell" title="No activity yet" text="When someone replies, follows or likes, it shows here.">
      <button type="button" class="button is-solid" onclick={() => compose.open()}>Write a post</button>
    </Empty>
  {/if}
{:else}
  {#each byAge(items) as [name, group] (name)}
    <section aria-label={name}>
      <h2 class="activity-age">{name}</h2>
      <ul>
        {#each group as item (item.id)}
          <ActivityRow {item} />
        {/each}
      </ul>
    </section>
  {/each}
  <div {@attach edge}></div>
  {#if isFetchNextPageError && !isFetchingNextPage}
    <p role="alert" class="list-note">
      Couldn't load more.
      <button type="button" class="link" onclick={() => void fetchNextPage()}>Try again</button>
    </p>
  {/if}
{/if}
