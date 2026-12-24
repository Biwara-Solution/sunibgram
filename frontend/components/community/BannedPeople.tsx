'use client';

import { useState } from 'react';
import { toast } from 'sonner';
import { EndlessList } from '@/components/shared/EndlessList';
import { PersonRow } from '@/components/shared/PersonRow';
import { Empty } from '@/components/ui/Empty';
import { Ask } from '@/components/ui/Modal';
import { useBannedPeople } from '@/hooks/useCommunities';
import { useBan, useLiftBan } from '@/hooks/useCommunityMutations';
import { errorText } from '@/lib/errorText';
import { dayMonth } from '@/lib/eventTime';
import type { BannedPerson } from '@/lib/services/communities';
import { useAuthStore } from '@/stores/authStore';

const MAX_REASON = 200;

/** The tab with banned people. Only for admins of the community. */
export function BannedPeople({ communityId, enabled }: { communityId: number; enabled: boolean }) {
  const myId = useAuthStore((s) => s.user?.id);
  const lift = useLiftBan(communityId);
  const about = ({ banned_by, banned_name, created_at, reason }: BannedPerson) => {
    const by = banned_by === myId ? ' by you' : banned_name && ` by ${banned_name}`;
    return `Banned${by}, ${dayMonth(created_at)}${reason && `. ${reason}`}`;
  };
  return (
    <>
      <p className="feed-intro">Only admins see this list. A banned person cannot join, ask to join or post here.</p>
      <EndlessList
        query={useBannedPeople(communityId, enabled)}
        className="people is-banned"
        id={(person) => person.user_id}
        row={(person) => (
          <PersonRow
            userId={person.user_id}
            username={person.username}
            avatarUrl={person.avatar_url}
            faculty={person.faculty}
            isFollowing={false}
            text={about(person)}
            action={
              <button
                type="button"
                className="button is-small"
                aria-label={`Lift ban of ${person.username}`}
                onClick={() => !lift.isPending && lift.mutate(person)}
              >
                Lift ban
              </button>
            }
          />
        )}
        empty={<Empty title="No one is banned" />}
      />
    </>
  );
}

interface AskBanProps {
  communityId: number;
  userId: number;
  username: string;
  onClose: () => void;
}

export function AskBan({ communityId, userId, username, onClose }: AskBanProps) {
  const [reason, setReason] = useState('');
  const ban = useBan(communityId);
  return (
    <Ask
      danger
      title={`Ban ${username}?`}
      text="They are removed and cannot come back until an admin lifts the ban."
      ok="Ban"
      busy={ban.isPending}
      error={ban.isError ? errorText(ban.error, "Couldn't ban them. Try again.") : undefined}
      onOk={() =>
        ban.mutate(
          { userId, reason: reason.trim() },
          {
            onSuccess: () => {
              onClose();
              toast(`${username} banned`);
            },
          },
        )
      }
      onClose={onClose}
    >
      <label className="field">
        Reason, for other admins
        <input
          value={reason}
          maxLength={MAX_REASON}
          placeholder="Optional"
          autoComplete="off"
          onChange={(e) => setReason(e.target.value)}
        />
      </label>
    </Ask>
  );
}
