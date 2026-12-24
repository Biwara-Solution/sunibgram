import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { voteOnPoll } from './api.ts';
import type { PollResponse, ThreadItem } from '#lib/features/posts/post.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { patchPost, postIdOf } from '#lib/features/posts/threadCache.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';

function withVote(poll: PollResponse, optionId: number): PollResponse {
  const before = poll.user_voted_option_id;
  if (before === optionId) return poll;
  const total = poll.total_votes + (before ? 0 : 1);
  return {
    ...poll,
    total_votes: total,
    user_voted_option_id: optionId,
    options: poll.options.map((option) => {
      const votes = option.vote_count + (option.option_id === optionId ? 1 : option.option_id === before ? -1 : 0);
      return { ...option, vote_count: votes, percent: (votes / total) * 100 };
    }),
  };
}

export function useVotePoll(post: () => ThreadItem) {
  const queryClient = useQueryClient();
  const id = $derived(postIdOf(post()));
  const setPoll = (change: (poll: PollResponse) => PollResponse) =>
    patchPost(queryClient, id, (item) => (item.poll ? { ...item, poll: change(item.poll) } : item));
  const mutation = createMutation(() => ({
    mutationFn: (optionId: number) => voteOnPoll(id, optionId, auth.token!),
    onMutate: (optionId) => {
      const before = post().poll!;
      setPoll((poll) => withVote(poll, optionId));
      return before;
    },
    onError: (error, optionId, before) => {
      if (before) setPoll(() => before);
      toastError(error, 'Vote was not counted.', () => mutation.mutate(optionId));
    },
  }));
  return mutation;
}
