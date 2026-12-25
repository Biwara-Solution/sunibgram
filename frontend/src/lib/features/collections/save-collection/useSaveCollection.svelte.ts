import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import type { CollectionInput } from '#lib/features/collections/collection.ts';
import { collectionsKey } from '#lib/features/collections/list-saved/useCollections.svelte.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { createCollection, deleteCollection, updateCollection } from './api.ts';

/** Without an id it makes a new collection. Returns the id. */
export function useSaveCollection() {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: async ({ id, ...input }: CollectionInput & { id?: number }) => {
      if (!id) return (await createCollection(input, auth.token!)).collection_id;
      await updateCollection(id, input, auth.token!);
      return id;
    },
    onSuccess: () => queryClient.invalidateQueries({ queryKey: collectionsKey }),
  }));
}

export function useDeleteCollection() {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (id: number) => deleteCollection(id, auth.token!),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: collectionsKey }),
  }));
}
