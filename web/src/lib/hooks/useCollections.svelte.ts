import { useQueryClient, createQuery, createMutation } from '@tanstack/svelte-query';
import {
  addToCollection,
  createCollection,
  deleteCollection,
  getCollectionPosts,
  getCollections,
  removeFromCollection,
  updateCollection,
  type CollectionInput,
  type CollectionList,
} from '#lib/services/collections.ts';
import { getBookmarks } from '#lib/services/threads.ts';
import { auth } from '#lib/stores/auth.svelte.ts';
import { patchPost } from '#lib/threadCache.ts';
import { toastError } from '#lib/toastError.ts';
import { usePostList } from './usePostList.svelte.ts';

export const collectionsKey = ['collections', 'list'];

export function useSavedPosts() {
  return usePostList(() => ['bookmarks', 'me'], getBookmarks);
}

export function useCollectionPosts(id: () => number) {
  return usePostList(
    () => ['collections', 'posts', id()],
    (params, token) => getCollectionPosts(id(), params, token),
  );
}

/** With a post, each collection says if the post is in it. */
export function useCollections(postId: () => number = () => 0) {
  return createQuery(() => ({
    queryKey: [...collectionsKey, postId()],
    queryFn: () => getCollections(auth.token!, postId()),
    enabled: !!auth.token,
  }));
}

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
