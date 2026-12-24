<script lang="ts">
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Joined from './Joined.svelte';
  import ToJoin from './ToJoin.svelte';

  const category = $derived(page.url.searchParams.get('category') ?? '');
  let creating = $state(false);
  const create = () => (creating = true);
</script>

<Page title="Communities">
  {#snippet extra()}
    <button type="button" class="button is-small" onclick={create}><Icon name="Plus" size={18} />Create</button>
  {/snippet}{#snippet phoneExtra()}
    <button type="button" class="icon-button" aria-label="Create a community" onclick={create}>
      <Icon name="Plus" size={22} />
    </button>
  {/snippet}
  <Joined />
  {#key category}
    <ToJoin {category} onCreate={create} />
  {/key}
  {#if creating}
    {#await import('#lib/features/communities/save-community/CommunityForm.svelte') then { default: CommunityForm }}
      <CommunityForm onClose={() => (creating = false)} onSaved={(id) => goto(`/communities/${id}`)} />
    {/await}
  {/if}
</Page>
