'use client';

import { useState } from 'react';
import { useFollowUser } from '@/hooks/useFollowUser';

interface FollowButtonProps {
  userId: number;
  username?: string;
  initialFollowing: boolean;
}

export function FollowButton({ userId, username, initialFollowing }: FollowButtonProps) {
  const [following, setFollowing] = useState(initialFollowing);
  const { follow, unfollow } = useFollowUser(userId);

  const toggle = (e: React.MouseEvent) => {
    e.preventDefault();
    e.stopPropagation();
    const action = following ? unfollow : follow;
    setFollowing(!following);
    action.mutate(undefined, { onError: () => setFollowing(following) });
  };

  return (
    <button
      type="button"
      aria-label={username && `${following ? 'Unfollow' : 'Follow'} ${username}`}
      onClick={toggle}
      className="button is-small"
    >
      {following ? 'Following' : 'Follow'}
    </button>
  );
}
