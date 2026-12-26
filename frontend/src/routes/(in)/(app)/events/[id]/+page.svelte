<script lang="ts">
  import { page } from '$app/state';
  import EventView from '#lib/features/events/show-event/EventView.svelte';
</script>

{#key page.params.id}
  <EventView id={page.params.id!} />
{/key}
