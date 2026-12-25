import { createQuery } from '@tanstack/svelte-query';
import { usePages } from '#lib/platform/lists/usePages.svelte.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { getCollectionPosts, getCollections } from './api.ts';
import { getBookmarks } from './posts.ts';

export const collectionsKey = ['collections', 'list'];

export function useSavedPosts() {
  return usePages(() => ['bookmarks', 'me'], getBookmarks);
}

export function useCollectionPosts(id: () => number) {
  return usePages(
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
