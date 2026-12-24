<script lang="ts">
  import { page } from '$app/state';
  import EventView from '#lib/components/events/EventView.svelte';
</script>

{#key page.params.id}
  <EventView id={page.params.id!} />
{/key}
