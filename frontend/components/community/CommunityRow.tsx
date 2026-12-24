'use client';

import Link from 'next/link';
import { Avatar } from '@/components/shared/Avatar';
import { Lock } from '@/components/ui/icons';
import { useJoin } from '@/hooks/useCommunityMutations';
import type { FoundCommunity } from '@/lib/services/explore';
import { offWhile } from '@/lib/offWhile';

export function CommunityRow({ community }: { community: FoundCommunity }) {
  const { community_id, community_name: name, description, category, is_private, is_join, is_requested, banner_url } = community;
  const join = useJoin(community_id, is_private, is_requested);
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
          {...offWhile(join.isPending)}
          onClick={() => join.mutate()}
        >
          {label}
        </button>
      )}
    </div>
  );
}
