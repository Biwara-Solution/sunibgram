'use client';

import { Suspense } from 'react';
import { ProfileView } from '@/components/profile/ProfileView';
import { useAuthStore } from '@/stores/authStore';

export default function MyProfilePage() {
  const userId = useAuthStore((s) => s.user?.id);
  return <Suspense>{userId && <ProfileView userId={userId} />}</Suspense>;
}
