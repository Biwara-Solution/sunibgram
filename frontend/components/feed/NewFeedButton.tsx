'use client';

import dynamic from 'next/dynamic';
import { useState } from 'react';
import { Plus } from '@/components/ui/icons';

const FeedForm = dynamic(() => import('./FeedForm').then((m) => m.FeedForm), { ssr: false });

export function NewFeedButton() {
  const [open, setOpen] = useState(false);
  return (
    <>
      <button type="button" className="icon-button" aria-label="Make a feed" onClick={() => setOpen(true)}>
        <Plus size={19} />
      </button>
      {open && <FeedForm onClose={() => setOpen(false)} />}
    </>
  );
}
