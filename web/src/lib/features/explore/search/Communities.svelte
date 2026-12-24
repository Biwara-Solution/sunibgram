<script lang="ts">
  import CommunityRow from '#lib/features/communities/CommunityRow.svelte';
  import { useFoundCommunities } from '#lib/features/communities/list-communities/useCommunities.svelte.ts';
  import Found from './Found.svelte';

  let { q }: { q: string } = $props();
  const query = useFoundCommunities(() => q);
</script>

<Found {q} {query} id={(c) => c.community_id}>
  {#snippet row(c)}
    <CommunityRow community={c} />
  {/snippet}
</Found>
