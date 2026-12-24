'use client';

import { useMutation, useQueryClient, type InfiniteData } from '@tanstack/react-query';
import Link from 'next/link';
import { toast } from 'sonner';
import { Avatar } from '@/components/shared/Avatar';
import { Lock } from '@/components/ui/icons';
import { cancelCommunityJoinRequest, joinCommunity, requestToJoinCommunity } from '@/lib/services/communities';
import type { FoundCommunity, FoundPage } from '@/lib/services/explore';
import { useAuthStore } from '@/stores/authStore';

/** Joins, asks to join, or takes the question back. The row changes at once. */
function useJoin({ community_id: id, is_private, is_requested }: FoundCommunity) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const change = (next: Partial<FoundCommunity>) =>
    queryClient.setQueriesData<InfiniteData<FoundPage<FoundCommunity>>>(
      { queryKey: ['explore', 'found', 'communities'] },
      (old) =>
        old && {
          ...old,
          pages: old.pages.map((page) => ({
            ...page,
            data: page.data.map((c) => (c.community_id === id ? { ...c, ...next } : c)),
          })),
        },
    );
  return useMutation({
    mutationFn: () => {
      if (!is_private) return joinCommunity(id, token!);
      return is_requested ? cancelCommunityJoinRequest(id, token!) : requestToJoinCommunity(id, token!);
    },
    onMutate: () => change(is_private ? { is_requested: !is_requested } : { is_join: true }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ['community', id] });
      void queryClient.invalidateQueries({ queryKey: ['communities'] });
    },
    onError: () => {
      change({ is_requested, is_join: false });
      toast.error(is_requested ? "Couldn't cancel the request. Try again." : "Couldn't join. Try again.");
    },
  });
}

export function CommunityRow({ community }: { community: FoundCommunity }) {
  const { community_id, community_name: name, description, category, is_private, is_join, is_requested, banner_url } = community;
  const join = useJoin(community);
  const href = `/communities/${community_id}`;
  const label = is_requested ? 'Requested. Cancel?' : is_private ? 'Ask to join' : 'Join';
  return (
    <div className="community-row">
      <Avatar username={name} avatarUrl={banner_url} size={48} className="is-square" />
      <div>
        <Link href={href} className="link">
          {name}
        </Link>
        {description && <p className="is-two-lines">{description}</p>}
        <p>
          {is_private && <Lock size={13} />}
          {[category, is_private ? 'private' : 'public'].filter(Boolean).join(', ')}
        </p>
      </div>
      {is_join ? (
        <Link href={href} className="button is-small" aria-label={`Open ${name}`}>
          Open
        </Link>
      ) : (
        <button
          type="button"
          className={is_private ? 'button is-small' : 'button is-solid is-small'}
          aria-label={`${label}, ${name}`}
          disabled={join.isPending}
          onClick={() => join.mutate()}
        >
          {label}
        </button>
      )}
    </div>
  );
}
