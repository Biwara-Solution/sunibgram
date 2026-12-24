'use client';

import { useParams } from 'next/navigation';
import { Suspense } from 'react';
import { ProfileView } from '@/components/profile/ProfileView';

export default function ProfilePage() {
  const userId = Number(useParams<{ userId: string }>().userId);
  return (
    <Suspense>
      <ProfileView key={userId} userId={userId} />
    </Suspense>
  );
}
