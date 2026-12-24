'use client';

import { useRouter, useSearchParams } from 'next/navigation';
import { Suspense } from 'react';
import { ActivityList } from '@/components/activity/ActivityList';
import { Page } from '@/components/layout/Page';
import { Check, ChevronDown } from '@/components/ui/icons';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { useActivityVisit, useLikeNotices } from '@/hooks/useActivity';
import { useUserSettings } from '@/hooks/useUserSettings';
import type { ActivityFilter } from '@/lib/services/notifications';

const FILTERS: Record<ActivityFilter, string> = {
  follows: 'Follows',
  replies: 'Replies',
  mentions: 'Mentions',
  quotes: 'Quotes',
  reposts: 'Reposts',
  communities: 'Communities',
};

function Activity() {
  useActivityVisit();
  const router = useRouter();
  const asked = useSearchParams().get('filter');
  const filter = asked && asked in FILTERS ? (asked as ActivityFilter) : null;
  const likesAreOff = useUserSettings().data?.like_notices === false;
  const setLikes = useLikeNotices();
  const show = (next: ActivityFilter | null) => router.replace(next ? `/notifications?filter=${next}` : '/notifications');

  const filterMenu = (
    <Menu
      label="Show"
      align="start"
      width={230}
      trigger={(props) => (
        <button {...props} className="button is-plain is-small" aria-label={`Show: ${filter ? FILTERS[filter] : 'All'}`}>
          {filter ? FILTERS[filter] : 'All'}
          <ChevronDown size={16} />
        </button>
      )}
    >
      {([null, ...Object.keys(FILTERS)] as (ActivityFilter | null)[]).map((name) => (
        <MenuItem
          key={name ?? 'all'}
          checked={name === filter}
          icon={name === filter && <Check size={18} />}
          onSelect={() => show(name)}
        >
          {name ? FILTERS[name] : 'All'}
        </MenuItem>
      ))}
      {likesAreOff && <MenuItem onSelect={() => setLikes(true)}>Turn on likes</MenuItem>}
    </Menu>
  );

  return (
    <Page title="Activity" beside={filterMenu}>
      <ActivityList
        key={filter}
        filter={filter}
        showAll={
          <button type="button" className="button" onClick={() => show(null)}>
            Show all activity
          </button>
        }
      />
    </Page>
  );
}

export default function ActivityPage() {
  return (
    <Suspense>
      <Activity />
    </Suspense>
  );
}
