<script lang="ts">
  import MediaList from '#lib/features/posts/media/MediaList.svelte';
  import { useProfileMedia } from './useProfilePosts.svelte.ts';
  import type { UserProfile } from '#lib/features/people/profile.ts';
  import Nothing from './Nothing.svelte';

  let { user, isOwn }: { user: UserProfile; isOwn?: boolean } = $props();
  const media = useProfileMedia(() => user.id);
</script>

<MediaList query={media}>
  {#snippet empty()}
    <Nothing list="media" {user} {isOwn} />
  {/snippet}
</MediaList>
