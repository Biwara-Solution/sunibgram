'use client';

import Link from 'next/link';
import type { ReactNode } from 'react';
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
  /** Sits at the end of the row, in place of the Follow button. */
  action?: ReactNode;
  /** Where profiles cannot be opened yet. */
  noLink?: boolean;
}

export function PersonRow({ userId, username, avatarUrl, faculty, isFollowing, text, action, noLink }: PersonRowProps) {
  const isMe = useAuthStore((s) => s.user?.id) === userId;
  return (
    <div className="person-row">
      <Avatar username={username} avatarUrl={avatarUrl} size={36} />
      <div>
        <p>
          {noLink ? (
            <b className="truncate">{username}</b>
          ) : (
            <Link href={`/profile/${userId}`} prefetch={false} className="link truncate">
              {username}
            </Link>
          )}
          <FacultyTag name={faculty} />
        </p>
        <p className="truncate">{text}</p>
      </div>
      {action ?? (!isMe && <FollowButton userId={userId} username={username} initialFollowing={isFollowing} />)}
    </div>
  );
}

export function PeopleLoading() {
  return (
    <div role="status" aria-label="Loading people" className="people">
      {[130, 170, 110, 150, 120].map((width) => (
        <div key={width} className="person-row">
          <span className="bone" style={{ width: 36, height: 36, borderRadius: '50%' }} />
          <span className="bone" style={{ width, height: 14 }} />
        </div>
      ))}
    </div>
  );
}
