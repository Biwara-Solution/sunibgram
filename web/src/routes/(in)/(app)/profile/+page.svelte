<script lang="ts">
  import ProfileView from '#lib/components/profile/ProfileView.svelte';
  import { auth } from '#lib/stores/auth.svelte.ts';
</script>

{#if auth.user?.id}
  <ProfileView userId={auth.user?.id} />
{/if}
