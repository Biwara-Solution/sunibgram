<script lang="ts" module>
  import Empty from '#lib/ui/state/Empty.svelte';
  import { useInsights } from './useInsights.svelte.ts';
  import { compose } from '#lib/features/posts/create-post/compose.svelte.ts';
  import InsightsFailed from '#lib/features/insights/InsightsFailed.svelte';
  import InsightsLoading from '#lib/features/insights/InsightsLoading.svelte';
  import Numbers from './Numbers.svelte';

  const PERIODS = [30, 7, 90];
</script>

<script lang="ts">
  let days = $state(PERIODS[0]);
  const insightsResult = useInsights(() => days);
  const { data, isError, isPlaceholderData, refetch } = $derived(insightsResult);
</script>

{#if data && !data.has_posts}
  <Empty title="No views yet" text="Numbers show after your first post.">
    <button type="button" class="button is-solid" onclick={() => compose.open()}>Write a post</button>
  </Empty>
{:else}
  <div class="insight-top">
    <p>Only you see this.</p>
    <label>
      Show<select value={days} onchange={(e) => (days = Number(e.currentTarget.value))}>
        {#each PERIODS as n (n)}
          <option value={n}>Last {n} days</option>
        {/each}
      </select>
    </label>
  </div>
  <!-- The numbers of the other period must not stand under the new one. -->
  {#if data && !isPlaceholderData}
    <Numbers {data} {days} />
  {:else if isError}
    <InsightsFailed onRetry={() => void refetch()} />
  {:else}
    <InsightsLoading />
  {/if}
{/if}
