<script lang="ts">
  import { useCommunityPosts } from './useCommunity.svelte.ts';
  import type { CommunitySort } from '#lib/features/communities/community.ts';

  let { id, sort }: { id: number; sort: CommunitySort } = $props();
  useCommunityPosts(
    () => id,
    () => sort,
  );
</script>
