<script lang="ts">
  import { page } from '$app/state';
  import Members from './Members.svelte';
</script>

{#key page.params.id}
  <Members />
{/key}
