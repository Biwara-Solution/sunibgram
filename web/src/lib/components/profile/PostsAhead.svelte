<script lang="ts">
  import { page } from '$app/state';
  import { useProfilePosts } from '#lib/hooks/useProfilePosts.svelte.ts';

  // The posts need only the id from the address, so they are asked for together with the profile.
  // The server refuses them for itself when the reader may not see them.
  let { userId }: { userId: number } = $props();
  useProfilePosts(
    () => userId,
    () => {
      const asked = page.url.searchParams.get('tab');
      return asked === 'replies' || asked === 'reposts' ? asked : 'threads';
    },
  );
</script>
