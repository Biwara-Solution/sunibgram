<script lang="ts">
  import { page } from '$app/state';
  import ProfileView from '#lib/components/profile/ProfileView.svelte';

  const userId = $derived(Number(page.params.userId));
</script>

{#key userId}
  <ProfileView {userId} />
{/key}
