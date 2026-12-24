import { visitFromPost } from '#lib/features/insights/count-visit/api.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';

// The author of a post sees how many people opened their profile from it, and how many followed.
const posts = new Map<number, number>(); // author, the post that led to their profile

function count(postId: number, followed: boolean) {
  const { token } = auth;
  // Losing one of these only makes a number one lower.
  if (token) visitFromPost(postId, followed, token).catch(() => {});
}

export function openedProfileFrom(authorId: number, postId: number) {
  if (auth.user?.id === authorId) return;
  posts.set(authorId, postId);
  count(postId, false);
}

/** The post is known when the button sits on it. On a profile it is the post that led there. */
export function followedFrom(authorId: number, onPost?: number) {
  const postId = onPost ?? (window.location.pathname === `/profile/${authorId}` ? posts.get(authorId) : undefined);
  if (postId) count(postId, true);
}
