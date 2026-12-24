<script lang="ts">
  import { useCommunityPosts } from '#lib/hooks/useCommunities.svelte.ts';
  import type { CommunitySort } from '#lib/services/communities.ts';

  let { id, sort }: { id: number; sort: CommunitySort } = $props();
  useCommunityPosts(
    () => id,
    () => sort,
  );
</script>
