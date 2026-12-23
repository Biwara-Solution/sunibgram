'use client';

import Link from 'next/link';
import { useAuthStore } from '@/stores/authStore';
import { Avatar } from './Avatar';
import { FacultyTag } from './FacultyTag';
import { FollowButton } from './FollowButton';

interface PersonRowProps {
  userId: number;
  username: string;
  avatarUrl?: string | null;
  faculty?: string | null;
  isFollowing: boolean;
  /** The second line: a name, or why this person is in the list. */
  text: string;
}

export function PersonRow({ userId, username, avatarUrl, faculty, isFollowing, text }: PersonRowProps) {
  const isMe = useAuthStore((s) => s.user?.id) === userId;
  return (
    <div className="person-row">
      <Avatar username={username} avatarUrl={avatarUrl} size={36} />
      <div>
        <p>
          <Link href={`/profile/${userId}`} className="link truncate">
            {username}
          </Link>
          <FacultyTag name={faculty} />
        </p>
        <p className="truncate">{text}</p>
      </div>
      {!isMe && <FollowButton userId={userId} username={username} initialFollowing={isFollowing} />}
    </div>
  );
}
