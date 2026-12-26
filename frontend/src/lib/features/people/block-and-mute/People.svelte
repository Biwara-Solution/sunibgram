<script lang="ts">
  import EndlessList from '#lib/ui/list/EndlessList.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import { usePages } from '#lib/platform/lists/usePages.svelte.ts';
  import type { ListPage } from '#lib/platform/lists/cursor.ts';
  import type { Person } from '#lib/features/people/person.ts';
  import BlockedRow from './BlockedRow.svelte';
  import { LISTS, type Kind } from './blockedAndMuted.ts';

  let { kind }: { kind: Kind } = $props();
  const { key, load, empty: title, how } = $derived(LISTS[kind]);
  const query = usePages<ListPage<Person>>(() => [key, 'me'], (...args) => load(...args));
</script>

<EndlessList {query} class="people" id={(person) => person.user_id}>
  {#snippet row(person)}
    <BlockedRow {person} {kind} />
  {/snippet}{#snippet empty()}
    <Empty {title} text={how} />
  {/snippet}
</EndlessList>
