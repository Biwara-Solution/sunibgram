<script lang="ts">
  import MediaList from '#lib/components/shared/MediaList.svelte';
  import { useProfileMedia } from '#lib/hooks/useProfilePosts.svelte.ts';
  import type { UserProfile } from '#lib/services/profile.ts';
  import Nothing from './Nothing.svelte';

  let { user, isOwn }: { user: UserProfile; isOwn?: boolean } = $props();
  const media = useProfileMedia(() => user.id);
</script>

<MediaList query={media}>
  {#snippet empty()}
    <Nothing list="media" {user} {isOwn} />
  {/snippet}
</MediaList>
