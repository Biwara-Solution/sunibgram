import type { ThreadMessageResponse } from '#lib/features/posts/post.ts';
import { api } from '#lib/platform/api/api.ts';

export function voteOnPoll(
  id: number | string,
  optionId: number,
  token: string
): Promise<ThreadMessageResponse> {
  return api.post<ThreadMessageResponse>(`/api/threads/${id}/poll/vote`, { option_id: optionId }, token);
}
