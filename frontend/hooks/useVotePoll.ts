'use client';

import { useMutation, useQueryClient } from '@tanstack/react-query';
import { toast } from 'sonner';
import { errorText } from '@/lib/errorText';
import { voteOnPoll, type PollResponse, type ThreadItem } from '@/lib/services/threads';
import { patchPost, postIdOf } from '@/lib/threadCache';
import { useAuthStore } from '@/stores/authStore';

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

export function useVotePoll(post: ThreadItem) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const id = postIdOf(post);
  const setPoll = (change: (poll: PollResponse) => PollResponse) =>
    patchPost(queryClient, id, (item) => (item.poll ? { ...item, poll: change(item.poll) } : item));

  return useMutation({
    mutationFn: (optionId: number) => voteOnPoll(id, optionId, token!),
    onMutate: (optionId) => {
      const before = post.poll!;
      setPoll((poll) => withVote(poll, optionId));
      return before;
    },
    onError: (error, _optionId, before) => {
      if (before) setPoll(() => before);
      toast.error(errorText(error, 'Vote was not counted. Try again.'));
    },
  });
}
