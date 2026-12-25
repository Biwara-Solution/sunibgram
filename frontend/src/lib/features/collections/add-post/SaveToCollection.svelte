<script lang="ts">
  import CollectionForm from '#lib/features/collections/save-collection/CollectionForm.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Modal from '#lib/ui/dialog/Modal.svelte';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { useCollections } from '#lib/features/collections/list-saved/useCollections.svelte.ts';
  import { useInCollection } from './useInCollection.svelte.ts';
  import { MAX_COLLECTIONS } from '#lib/features/collections/collection.ts';

  let { postId, onClose }: { postId: number; onClose: () => void } = $props();
  const list = useCollections(() => postId);
  const put = useInCollection();
  let naming = $state(false);
  const collections = $derived(list.data?.data ?? []);
</script>

<Modal title="Save to a collection" closeLabel="Done" width={420} {onClose}>
  <div style:padding="8px 20px 16px">
    {#if list.isPending}
      <span class="bone" style:height="132px"></span>
    {/if}
    {#if list.isError}
      <Problem retry={() => void list.refetch()}>
        Couldn't load your collections.
      </Problem>
    {/if}
    {#each collections as c (c.id)}
      <label class="choice" style:min-height="52px">
        <span class="truncate" style:flex="1" style:font-weight="500">
          {c.name}
        </span>
        <input
          type="checkbox"
          checked={c.has_post}
          onchange={(e) => put.mutate({ collectionId: c.id, postId, on: e.currentTarget.checked })}
        />
      </label>
    {/each}
    {#if list.data && collections.length === 0}
      <p style:padding="12px 0" style:color="var(--sec)">
        Collections keep saved posts together, for one course or one project.
      </p>
    {/if}
    {#if list.data && collections.length < MAX_COLLECTIONS}
      <button type="button" class="button" style:margin-top="8px" onclick={() => (naming = true)}>
        <Icon name="Plus" size={18} /> New collection
      </button>
    {/if}
  </div>
  {#if naming}
    <CollectionForm
      onSaved={(collectionId) => put.mutate({ collectionId, postId, on: true })}
      onClose={() => (naming = false)}
    />
  {/if}
</Modal>
