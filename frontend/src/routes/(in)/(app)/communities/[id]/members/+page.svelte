<script lang="ts">
  import { page } from '$app/state';
  import Members from '#lib/features/communities/members/Members.svelte';
</script>

{#key page.params.id}
  <Members />
{/key}
