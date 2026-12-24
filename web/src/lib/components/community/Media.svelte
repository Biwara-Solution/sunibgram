<script lang="ts">
  import MediaList from '#lib/components/shared/MediaList.svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import { useCommunityMedia } from '#lib/hooks/useCommunities.svelte.ts';

  let { id }: { id: number } = $props();
  const media = useCommunityMedia(() => id);
</script>

<MediaList query={media}>
  {#snippet empty()}
    <Empty icon="ImageIcon" title="No photos yet" text="Photos and videos from posts here show in this tab." />
  {/snippet}
</MediaList>
