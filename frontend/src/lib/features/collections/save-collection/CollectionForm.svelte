<script lang="ts">
  import { untrack } from 'svelte';
  import Modal from '#lib/ui/dialog/Modal.svelte';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useSaveCollection } from './useSaveCollection.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import { MAX_COLLECTION_NAME, type Collection } from '#lib/features/collections/collection.ts';

  interface CollectionFormProps {
    /** Without it, the window makes a new collection. */
    collection?: Collection;
    onSaved?: (id: number) => void;
    onClose: () => void;
  }
  let { collection, onSaved, onClose }: CollectionFormProps = $props();
  const id = $props.id();
  const save = useSaveCollection();
  let name = $state(untrack(() => collection?.name ?? ''));
  let description = $state(untrack(() => collection?.description ?? ''));
</script>

<Modal title={collection ? 'Edit collection' : 'New collection'} closeLabel="Cancel" width={440} {onClose}>
  {#snippet footer()}
    {#if save.isError}
      <Problem>
        {errorText(save.error, 'The collection was not saved. Try again.')}
      </Problem>
    {/if}
    <button type="submit" form={id} class="button is-solid" {...offWhile(!name.trim() || save.isPending)}>
      {collection ? 'Save changes' : 'Create collection'}
    </button>
  {/snippet}
  <form
    {id}
    style:display="grid"
    style:gap="16px"
    style:padding="20px"
    onsubmit={(e) => {
      e.preventDefault();
      save.mutate(
        { id: collection?.id, name: name.trim(), description: description.trim() || undefined },
        {
          onSuccess: (savedId) => {
            onSaved?.(savedId);
            onClose();
          },
        },
      );
    }}
  >
    <label class="field">
      <span>Name</span>
      <input
        data-autofocus
        value={name}
        maxlength={MAX_COLLECTION_NAME}
        placeholder="For example, Study resources"
        oninput={(e) => (name = e.currentTarget.value)}
      />
      <small>Up to {MAX_COLLECTION_NAME} characters.</small>
    </label>
    <label class="field">
      <span>What goes in it?</span>
      <textarea
        rows={3}
        value={description}
        maxlength={200}
        placeholder="Optional"
        oninput={(e) => (description = e.currentTarget.value)}></textarea>
    </label>
  </form>
</Modal>
