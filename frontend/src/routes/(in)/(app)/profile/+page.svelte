<script lang="ts">
  import ProfileView from '#lib/features/people/show-profile/ProfileView.svelte';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
</script>

{#if auth.user?.id}
  <ProfileView userId={auth.user?.id} />
{/if}
