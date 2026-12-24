<script lang="ts" module>
  import CommunityRow from '#lib/components/community/CommunityRow.svelte';
  import { useJoinedCommunities } from '#lib/hooks/useCommunities.svelte.ts';

  /** How many of the reader's own communities show before "Show all". */
  const FEW = 5;
</script>

<script lang="ts">
  const joined = useJoinedCommunities();
  const communities = $derived(joined.data);
  let showsAll = $state(false);
</script>

{#if joined.isError && !communities}
  <p role="alert" class="list-note">
    Couldn't load your communities.
    <button type="button" class="link" onclick={() => void joined.refetch()}>Try again</button>
  </p>
{:else if communities?.length}
  <section>
    <header class="search-title">
      <h2>Your communities</h2>
      {#if communities.length > FEW}
        <button type="button" class="button is-plain is-small" onclick={() => (showsAll = !showsAll)}>
          {showsAll ? 'Show fewer' : `Show all ${communities.length}`}
        </button>
      {/if}
    </header>
    <ul>
      {#each showsAll ? communities : communities.slice(0, FEW) as community (community.community_id)}
        <li>
          <CommunityRow {community} />
        </li>
      {/each}
    </ul>
  </section>
{/if}
