'use client';

import { useState } from 'react';
import { Ask } from '@/components/ui/Modal';
import { useIsRequested } from '@/hooks/useFollowRequests';
import { useFollowUser } from '@/hooks/useFollowUser';

interface FollowButtonProps {
  userId: number;
  username: string;
  initialFollowing: boolean;
  /** Following it is a request, and leaving it means asking again. */
  isPrivate?: boolean;
  followsYou?: boolean;
  className?: string;
}

export function FollowButton({ userId, username, initialFollowing, isPrivate, followsYou, className = 'button is-small' }: FollowButtonProps) {
  const [following, setFollowing] = useState(initialFollowing);
  // Follows the page, so nobody has to mount the button again, which would drop the keyboard focus.
  const [seen, setSeen] = useState(initialFollowing);
  if (seen !== initialFollowing) {
    setSeen(initialFollowing);
    setFollowing(initialFollowing);
  }
  const [asking, setAsking] = useState(false);
  const requested = useIsRequested(userId);
  const { follow, unfollow } = useFollowUser(userId);

  const start = () => {
    setFollowing(!isPrivate);
    follow.mutate(undefined, {
      onSuccess: (answer) => setFollowing(!answer.requested),
      onError: () => setFollowing(false),
    });
  };
  const stop = () => {
    setAsking(false);
    setFollowing(false);
    unfollow.mutate(undefined, { onError: () => setFollowing(!requested) });
  };

  const [label, action] = requested
    ? [isPrivate ? 'Requested. Cancel?' : 'Requested', stop]
    : following
      ? ['Following', isPrivate ? () => setAsking(true) : stop]
      : [isPrivate ? 'Ask to follow' : followsYou ? 'Follow back' : 'Follow', start];

  return (
    <>
      <button
        type="button"
        aria-label={`${label} ${username}`}
        className={following || requested ? className.replace(' is-solid', '') : className}
        onClick={(e) => {
          e.stopPropagation();
          action();
        }}
      >
        {label}
      </button>
      {asking && (
        <Ask
          danger
          title={`Unfollow ${username}?`}
          text="Their account is private. You will have to ask to follow them again."
          ok="Unfollow"
          onOk={stop}
          onClose={() => setAsking(false)}
        />
      )}
    </>
  );
}
