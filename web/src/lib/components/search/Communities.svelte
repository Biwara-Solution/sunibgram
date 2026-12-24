<script lang="ts">
  import CommunityRow from '#lib/components/community/CommunityRow.svelte';
  import { useFoundCommunities } from '#lib/hooks/useCommunities.svelte.ts';
  import Found from './Found.svelte';

  let { q }: { q: string } = $props();
  const query = useFoundCommunities(() => q);
</script>

<Found {q} {query} id={(c) => c.community_id}>
  {#snippet row(c)}
    <CommunityRow community={c} />
  {/snippet}
</Found>
