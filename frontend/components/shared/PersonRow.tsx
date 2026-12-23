'use client';

import Link from 'next/link';
import { useMyProfile } from '@/hooks/useMyProfile';
import type { ExplorePerson } from '@/lib/services/explore';
import { Avatar } from './Avatar';
import { FacultyTag } from './FacultyTag';
import { FollowButton } from './FollowButton';

function useReason(person: ExplorePerson): string {
  const { data: me } = useMyProfile();
  if (person.mutualCount === 1) return '1 person you follow follows them';
  if (person.mutualCount > 1) return `${person.mutualCount} people you follow follow them`;
  if (person.faculty && person.faculty === me?.faculty?.faculty_name) return 'In your faculty';
  return person.name;
}

export function PersonRow({ person }: { person: ExplorePerson }) {
  const reason = useReason(person);
  return (
    <div style={{ display: 'flex', alignItems: 'center', gap: 11, padding: '9px 0' }}>
      <Avatar username={person.username} avatarUrl={person.userProfilePic} size={36} />
      <div style={{ flex: 1, minWidth: 0 }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
          <Link href={`/profile/${person.userId}`} className="link truncate" style={{ fontSize: 14.5, fontWeight: 600 }}>
            {person.username}
          </Link>
          <FacultyTag name={person.faculty} />
        </div>
        <div style={{ color: 'var(--ter)', fontSize: 13, lineHeight: '18px' }}>{reason}</div>
      </div>
      <FollowButton userId={person.userId} username={person.username} initialFollowing={person.isFollowing} />
    </div>
  );
}
