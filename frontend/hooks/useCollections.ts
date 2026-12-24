'use client';

import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { toast } from 'sonner';
import { errorText } from '@/lib/errorText';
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
} from '@/lib/services/collections';
import { getBookmarks } from '@/lib/services/threads';
import { patchPost } from '@/lib/threadCache';
import { useAuthStore } from '@/stores/authStore';
import { usePostList } from './usePostList';

export const collectionsKey = ['collections', 'list'];

export const useSavedPosts = () => usePostList(['bookmarks', 'me'], getBookmarks);

export const useCollectionPosts = (id: number) =>
  usePostList(['collections', 'posts', id], (params, token) => getCollectionPosts(id, params, token));

/** With a post, each collection says if the post is in it. */
export function useCollections(postId = 0) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: [...collectionsKey, postId],
    queryFn: () => getCollections(token!, postId),
    enabled: !!token,
  });
}

/** Without an id it makes a new collection. Returns the id. */
export function useSaveCollection() {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async ({ id, ...input }: CollectionInput & { id?: number }) => {
      if (!id) return (await createCollection(input, token!)).collection_id;
      await updateCollection(id, input, token!);
      return id;
    },
    onSuccess: () => queryClient.invalidateQueries({ queryKey: collectionsKey }),
  });
}

export function useDeleteCollection() {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: number) => deleteCollection(id, token!),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: collectionsKey }),
  });
}

interface InCollection {
  collectionId: number;
  postId: number;
  on: boolean;
}

/** Puts a post in a collection or takes it out. */
export function useInCollection() {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();

  const mark = ({ collectionId, postId, on }: InCollection) =>
    queryClient.setQueryData<CollectionList>([...collectionsKey, postId], (list) =>
      list && { ...list, data: list.data.map((c) => (c.id === collectionId ? { ...c, has_post: on } : c)) },
    );

  return useMutation({
    scope: { id: 'collections' },
    mutationFn: ({ collectionId, postId, on }: InCollection) =>
      (on ? addToCollection : removeFromCollection)(collectionId, postId, token!),
    onMutate: mark,
    onError: (error, change) => {
      mark({ ...change, on: !change.on });
      toast.error(errorText(error, "Couldn't save that. Try again."));
    },
    onSuccess: (_data, { collectionId, postId, on }) => {
      if (on) patchPost(queryClient, postId, (post) => (post.is_bookmarked ? post : { ...post, is_bookmarked: true }));
      queryClient.removeQueries({ queryKey: ['bookmarks', 'me'], type: 'inactive' });
      void queryClient.invalidateQueries({ queryKey: collectionsKey });
      void queryClient.invalidateQueries({ queryKey: ['collections', 'posts', collectionId] });
    },
  });
}
