<script lang="ts" module>
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import type { Snippet } from 'svelte';
  import PaneLink from '#lib/features/navigation/page/PaneLink.svelte';
  import TwoPane from '#lib/features/navigation/page/TwoPane.svelte';
  import CollectionForm from '#lib/features/collections/save-collection/CollectionForm.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { useCollections } from '#lib/features/collections/list-saved/useCollections.svelte.ts';
  import { MAX_COLLECTIONS } from '#lib/features/collections/collection.ts';
  import { shortCount } from '#lib/ui/text/numbers.ts';

  const posts = (n: number) => `${shortCount(n)} ${n === 1 ? 'post' : 'posts'}`;
</script>

<script lang="ts">
  let { children }: { children: Snippet } = $props();
  let creating = $state(false);
  const collectionsResult = useCollections();
  const { data, isPending, isError, refetch } = $derived(collectionsResult);
  const collections = $derived(data?.data ?? []);
  const isFull = $derived(collections.length >= MAX_COLLECTIONS);
</script>

<TwoPane show={page.url.pathname === '/bookmarks' ? 'list' : 'page'} title="Saved">
  {#snippet extra()}
    <button
      type="button"
      class="icon-button"
      aria-label="New collection"
      title={isFull ? `You can have ${MAX_COLLECTIONS} collections` : 'New collection'}
      disabled={isFull}
      onclick={() => (creating = true)}
    >
      <Icon name="Plus" size={22} />
    </button>
  {/snippet}
  {#snippet list()}
    <PaneLink
      href="/bookmarks/all"
      current={page.url.pathname === '/bookmarks' || page.url.pathname === '/bookmarks/all'}
      icon="Bookmark"
      title="All saved posts"
      text={data && posts(data.saved_count)}
    />
    {#if isPending}
      <span class="bone" style:height="136px" style:border-radius="0"></span>
    {/if}
    {#if isError}
      <p role="alert" class="list-note">
        Couldn't load your collections.
        <button type="button" class="link" onclick={() => void refetch()}>Try again</button>
      </p>
    {/if}
    {#each collections as c (c.id)}
      <PaneLink
        href={`/bookmarks/collections/${c.id}`}
        current={page.url.pathname === `/bookmarks/collections/${c.id}`}
        icon="Folder"
          title={c.name}
        text={posts(c.item_count)}
      />
    {/each}
    {#if data && collections.length === 0}
      <p class="list-note">Collections keep saved posts together, for one course or one project.</p>
    {/if}
    {#if creating}
      <CollectionForm onSaved={(id) => goto(`/bookmarks/collections/${id}`)} onClose={() => (creating = false)} />
    {/if}
  {/snippet}
  {@render children()}
</TwoPane>
