import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import { blockUser, unblockUser } from './blocks.ts';
import { muteUser, unmuteUser } from './mutes.ts';
import type { UserProfile } from '#lib/features/people/profile.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { removePostsBy } from '#lib/features/posts/threadCache.ts';
import { toastError } from '#lib/platform/errors/toastError.ts';

const ACTIONS = {
  mute: { flag: 'is_muted', list: 'muted-users', on: muteUser, off: unmuteUser, done: ['Muted', 'Unmuted'] },
  block: { flag: 'is_blocked', list: 'blocked-users', on: blockUser, off: unblockUser, done: ['Blocked', 'Unblocked'] },
} as const;

/** Mute and block, from someone's profile and from the lists in Settings. */
export function useAccountAction(userId: () => number, username: () => string) {
  const queryClient = useQueryClient();
  const set = (kind: keyof typeof ACTIONS, on: boolean) =>
    queryClient.setQueryData<UserProfile>(['profile', userId()], (old) => old && { ...old, [ACTIONS[kind].flag]: on });
  const mutation = createMutation(() => ({
    mutationFn: ({ kind, on }: { kind: keyof typeof ACTIONS; on: boolean }) =>
      (on ? ACTIONS[kind].on : ACTIONS[kind].off)(userId(), auth.token!),
    onMutate: ({ kind, on }) => {
      // Their posts load as soon as the block is gone here, so it has to be gone on the server first.
      if (kind === 'mute' || on) set(kind, on);
    },
    onError: (error, { kind, on }) => {
      set(kind, !on);
      toastError(error, "Couldn't save that.", () => mutation.mutate({ kind, on }));
    },
    onSuccess: (_data, { kind, on }) => {
      if (kind === 'block') {
        queryClient.removeQueries({ queryKey: ['threads', userId()] });
        void queryClient.invalidateQueries({ queryKey: ['profile', 'me'] });
        void queryClient.invalidateQueries({ queryKey: ['chat'] });
      }
      if (on) removePostsBy(queryClient, userId());
      else set(kind, false);
      toast(`${ACTIONS[kind].done[on ? 0 : 1]} ${username()}`, {
        action: on ? { label: 'Undo', onClick: () => mutation.mutate({ kind, on: false }) } : undefined,
      });
      void queryClient.invalidateQueries({ queryKey: ['profile', userId()] });
      void queryClient.invalidateQueries({ queryKey: [ACTIONS[kind].list] });
    },
  }));
  return {
    get act() {
      return mutation.mutate;
    },
    get isPending() {
      return mutation.isPending;
    },
  };
}
