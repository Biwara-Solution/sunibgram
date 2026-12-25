<script lang="ts">
  import Page from '#lib/features/navigation/page/Page.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import type { Community } from '#lib/features/communities/community.ts';
  import Content from './Content.svelte';
  import Head from './Head.svelte';
  import Options from './Options.svelte';

  let { community }: { community: Community } = $props();
  const isPrivate = $derived(community.visibility === 'PRIVATE');
</script>

{#snippet options()}<Options {community} />{/snippet}

<Page title={community.name} back="/communities" extra={options} phoneExtra={options}>
  <Head {community} />
  {#if isPrivate && !community.role}
    <Empty
      icon="Lock"
      title="Members only"
      text={community.is_requested
        ? 'An admin has your request. You get a message in Activity when they accept it.'
        : 'Ask to join. An admin will see your request in their activity.'}
    />
  {:else}
    <Content {community} />
  {/if}
</Page>
