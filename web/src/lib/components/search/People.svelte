<script lang="ts">
  import { useFoundPeople } from '#lib/hooks/useSearch.svelte.ts';
  import Found from './Found.svelte';
  import Person from './Person.svelte';

  let { q }: { q: string } = $props();
  const query = useFoundPeople(() => q);
</script>

<Found {q} {query} class="people" id={(p) => p.userId}>
  {#snippet row(p)}
    <Person person={p} {q} />
  {/snippet}
</Found>
