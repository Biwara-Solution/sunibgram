import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import type { CollectionList } from '#lib/features/collections/collection.ts';
import { collectionsKey } from '#lib/features/collections/list-saved/useCollections.svelte.ts';
import { patchPost } from '#lib/features/posts/threadCache.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { addToCollection, removeFromCollection } from './api.ts';

interface InCollection {
  collectionId: number;
  postId: number;
  on: boolean;
}

/** Puts a post in a collection or takes it out. */
export function useInCollection() {
  const queryClient = useQueryClient();
  const mark = ({ collectionId, postId, on }: InCollection) =>
    queryClient.setQueryData<CollectionList>(
      [...collectionsKey, postId],
      (list) => list && { ...list, data: list.data.map((c) => (c.id === collectionId ? { ...c, has_post: on } : c)) },
    );
  const mutation = createMutation(() => ({
    scope: { id: 'collections' },
    mutationFn: ({ collectionId, postId, on }: InCollection) =>
      (on ? addToCollection : removeFromCollection)(collectionId, postId, auth.token!),
    onMutate: mark,
    onError: (error, change) => {
      mark({ ...change, on: !change.on });
      toastError(error, "Couldn't save that.", () => mutation.mutate(change));
    },
    onSuccess: (_data, { collectionId, postId, on }) => {
      if (on) patchPost(queryClient, postId, (post) => (post.is_bookmarked ? post : { ...post, is_bookmarked: true }));
      queryClient.removeQueries({ queryKey: ['bookmarks', 'me'], type: 'inactive' });
      void queryClient.invalidateQueries({ queryKey: collectionsKey });
      void queryClient.invalidateQueries({ queryKey: ['collections', 'posts', collectionId] });
    },
  }));
  return mutation;
}
