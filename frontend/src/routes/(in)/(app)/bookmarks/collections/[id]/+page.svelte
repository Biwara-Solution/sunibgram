<script lang="ts">
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import { toast } from 'svelte-sonner';
  import PostList from '#lib/features/posts/list/PostList.svelte';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import ChoosePosts from '#lib/features/collections/add-post/ChoosePosts.svelte';
  import CollectionForm from '#lib/features/collections/save-collection/CollectionForm.svelte';
  import Ask from '#lib/ui/dialog/Ask.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Menu from '#lib/ui/menu/Menu.svelte';
  import MenuItem from '#lib/ui/menu/MenuItem.svelte';
  import { useCollectionPosts, useCollections } from '#lib/features/collections/list-saved/useCollections.svelte.ts';
  import { useDeleteCollection } from '#lib/features/collections/save-collection/useSaveCollection.svelte.ts';
  import { postIdOf } from '#lib/features/posts/threadCache.ts';

  const id = $derived(Number(page.params.id));
  // Closed again when the address shows another collection.
  let opened = $derived.by((): 'edit' | 'add' | 'delete' | undefined => {
    void id;
    return undefined;
  });
  const collections = useCollections();
  const posts = useCollectionPosts(() => id);
  const remove = useDeleteCollection();
  const collection = $derived(collections.data?.data.find((c) => c.id === id));
  const close = () => (opened = undefined);
</script>

{#snippet menu()}
  <Menu label="Edit or delete this collection">
      {#snippet trigger(props)}
        <button {...props} class="icon-button" aria-label="Edit or delete this collection">
          <Icon name="MoreHorizontal" size={22} />
        </button>
      {/snippet}
      <MenuItem icon="Plus" onSelect={() => (opened = 'add')}>Add posts</MenuItem>
      <MenuItem icon="Pencil" onSelect={() => (opened = 'edit')}>Edit</MenuItem>
      <MenuItem danger icon="Trash2" onSelect={() => (opened = 'delete')}>Delete collection</MenuItem>
    </Menu>
{/snippet}

<!-- Another collection starts its own list. -->
{#key id}
  {#if collections.data && !collection}
    <Page title="Collection" back="/bookmarks">
      <Empty title="No collection here" text="The link is wrong, or you deleted it.">
        <a href="/bookmarks/all" class="button">All saved posts</a>
      </Empty>
    </Page>
  {:else}
    <Page title={collection?.name ?? 'Collection'} back="/bookmarks" extra={collection ? menu : undefined}>
      {#snippet phoneExtra()}
        {#if collection}
          {@render menu()}
        {:else}
          <span></span>
        {/if}
      {/snippet}
      {#if collection?.description}
        <p class="feed-intro">{collection.description}</p>
      {/if}
      <PostList name={`collection-${id}`} query={posts}>
        {#snippet empty()}
          <Empty title="This collection is empty" text="Add posts that you saved.">
            <button type="button" class="button is-solid" onclick={() => (opened = 'add')}>Choose posts</button>
          </Empty>
        {/snippet}
      </PostList>
      {#if opened === 'edit'}
        <CollectionForm {collection} onClose={close} />
      {/if}
      {#if opened === 'add'}
        <ChoosePosts
          collectionId={id}
          has={new Set(posts.data?.pages.flatMap((page) => page.data.map(postIdOf)))}
          onClose={close}
        />
      {/if}
      {#if opened === 'delete' && collection}
        <Ask
          title={`Delete ${collection.name}?`}
          text="The posts stay in All saved posts."
          ok="Delete collection"
          danger
          busy={remove.isPending}
          error={remove.isError ? "The collection wasn't deleted. Try again." : undefined}
          onOk={() =>
            remove.mutate(id, {
              onSuccess: () => {
                toast('Collection deleted');
                void goto('/bookmarks', { replace: true });
              },
            })}
          onClose={close}
        />
      {/if}
    </Page>
  {/if}
{/key}
