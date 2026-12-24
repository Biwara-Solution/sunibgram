'use client';

import { useParams } from 'next/navigation';
import { Suspense } from 'react';
import { CommunityView } from '@/components/community/CommunityView';

export default function CommunityPage() {
  const id = Number(useParams<{ id: string }>().id);
  return (
    <Suspense>
      <CommunityView key={id} id={id} />
    </Suspense>
  );
}
