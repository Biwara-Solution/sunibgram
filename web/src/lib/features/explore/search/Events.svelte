<script lang="ts">
  import CampusEventRow from '#lib/features/events/list-events/CampusEventRow.svelte';
  import { useFoundEvents } from '#lib/features/events/list-events/useEvents.svelte.ts';
  import Found from './Found.svelte';

  let { q }: { q: string } = $props();
  const query = useFoundEvents(() => q);
</script>

<Found {q} {query} id={(e) => e.id}>
  {#snippet row(e)}
    <CampusEventRow event={e} />
  {/snippet}
</Found>
