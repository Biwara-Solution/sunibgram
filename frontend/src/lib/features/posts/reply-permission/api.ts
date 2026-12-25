import type { ThreadMessageResponse } from '#lib/features/posts/post.ts';
import { api } from '#lib/platform/api/api.ts';

/** Who can reply to a post outside a community. In a community its members can. */
export const REPLY_CHOICES = [
  { value: 'EVERYONE', label: 'Anyone can reply' },
  { value: 'FOLLOWING', label: 'People you follow can reply' },
  { value: 'MUTUAL', label: 'People who follow you back can reply' },
];

export function updateReplyPermission(
  id: number | string,
  replyPermission: string,
  token: string
): Promise<ThreadMessageResponse> {
  return api.patch<ThreadMessageResponse>(`/api/threads/${id}/reply-permission`, { reply_permission: replyPermission }, token);
}
