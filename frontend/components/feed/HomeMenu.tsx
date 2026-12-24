'use client';

import dynamic from 'next/dynamic';
import { useRouter } from 'next/navigation';
import { useState } from 'react';
import { Columns, List } from '@/components/ui/icons';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { useMediaQuery } from '@/hooks/useMediaQuery';

const FeedOrder = dynamic(() => import('./FeedOrder').then((m) => m.FeedOrder), { ssr: false });

/** At the right of the title of Home. */
export function HomeMenu() {
  const router = useRouter();
  const hasSpace = useMediaQuery('(min-width: 1100px)');
  const [ordering, setOrdering] = useState(false);
  return (
    <>
      <Menu
        label="Feed options"
        trigger={(props) => (
          <button {...props} className="icon-button" aria-label="Feed options">
            <Columns size={22} />
          </button>
        )}
      >
        {hasSpace && (
          <MenuItem icon={<Columns size={19} />} onSelect={() => router.push('/columns')}>
            Open columns
          </MenuItem>
        )}
        <MenuItem icon={<List size={19} />} onSelect={() => setOrdering(true)}>
          Order of your feeds
        </MenuItem>
      </Menu>
      {ordering && <FeedOrder onClose={() => setOrdering(false)} />}
    </>
  );
}
