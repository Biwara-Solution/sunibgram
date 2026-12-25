<script lang="ts">
  import { page } from '$app/state';
  import CommunityView from '#lib/features/communities/show-community/CommunityView.svelte';

  const id = $derived(Number(page.params.id));
</script>

{#key id}
  <CommunityView {id} />
{/key}
