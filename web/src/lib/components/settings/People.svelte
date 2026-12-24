<script lang="ts">
  import EndlessList from '#lib/components/shared/EndlessList.svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import { usePostList } from '#lib/hooks/usePostList.svelte.ts';
  import type { FoundPage } from '#lib/services/explore.ts';
  import type { Person } from '#lib/services/follows.ts';
  import BlockedRow from './BlockedRow.svelte';
  import { LISTS, type Kind } from './blockedAndMuted.ts';

  let { kind }: { kind: Kind } = $props();
  const { key, load, empty: title, how } = $derived(LISTS[kind]);
  const query = usePostList<FoundPage<Person>>(() => [key, 'me'], (...args) => load(...args));
</script>

<EndlessList {query} class="people" id={(person) => person.user_id}>
  {#snippet row(person)}
    <BlockedRow {person} {kind} />
  {/snippet}{#snippet empty()}
    <Empty {title} text={how} />
  {/snippet}
</EndlessList>
