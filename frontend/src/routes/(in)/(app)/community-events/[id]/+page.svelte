<script lang="ts">
  import { page } from '$app/state';
  import CommunityEventView from '#lib/features/community-events/show-event/CommunityEventView.svelte';
</script>

{#key page.params.id}
  <CommunityEventView id={Number(page.params.id)} />
{/key}
