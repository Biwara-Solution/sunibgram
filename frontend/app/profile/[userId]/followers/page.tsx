'use client';

import Link from 'next/link';
import { useParams, useSearchParams } from 'next/navigation';
import { Suspense } from 'react';
import { Page } from '@/components/layout/Page';
import { PeopleList } from '@/components/profile/PeopleList';
import { useProfile } from '@/hooks/useProfile';
import { useAuthStore } from '@/stores/authStore';

function People() {
  const userId = Number(useParams<{ userId: string }>().userId);
  const kind = useSearchParams().get('tab') === 'following' ? 'following' : 'followers';
  const isOwn = useAuthStore((s) => s.user?.id) === userId;
  const { data: user } = useProfile(userId);
  const path = `/profile/${userId}/followers`;
  const name = user?.username ?? 'They';
  const nobody =
    kind === 'followers'
      ? isOwn ? 'Nobody follows you yet' : `Nobody follows ${user?.username ?? 'them'} yet`
      : isOwn ? 'You follow nobody yet' : `${name} ${user ? 'follows' : 'follow'} nobody yet`;

  return (
    <Page title={user?.username ?? 'People'} tabTitle={`Followers of ${user?.username ?? 'this person'}`} back={`/profile/${userId}`}>
      <nav className="tabs" aria-label="People">
        <Link replace scroll={false} href={path} aria-current={kind === 'followers' ? 'page' : undefined}>
          Followers
        </Link>
        <Link replace scroll={false} href={`${path}?tab=following`} aria-current={kind === 'following' ? 'page' : undefined}>
          Following
        </Link>
      </nav>
      <PeopleList key={kind} userId={userId} kind={kind} empty={nobody} />
    </Page>
  );
}

export default function FollowersPage() {
  return (
    <Suspense>
      <People />
    </Suspense>
  );
}
