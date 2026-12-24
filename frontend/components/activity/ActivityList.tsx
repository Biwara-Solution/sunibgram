'use client';

import type { ReactNode } from 'react';
import { ActivityRow } from '@/components/activity/ActivityRow';
import { AlertTriangle, Bell } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { useActivity } from '@/hooks/useActivity';
import { useInfiniteScroll } from '@/hooks/useInfiniteScroll';
import type { ActivityFilter, ActivityItem } from '@/lib/services/notifications';
import { parseTime } from '@/lib/utils';
import { useComposeStore } from '@/stores/composeStore';

const NOTHING: Record<ActivityFilter, [string, string]> = {
  follows: ['No follows', 'New followers show here.'],
  replies: ['No replies', 'Nobody has replied to you yet.'],
  mentions: ['No mentions', 'Nobody has mentioned you yet.'],
  quotes: ['No quotes', 'Nobody has quoted you yet.'],
  reposts: ['No reposts', 'Nobody has reposted you yet.'],
  communities: ['Nothing from communities', 'Join requests and event invites show here.'],
};

const DAY = 24 * 60 * 60_000;

function byAge(items: ActivityItem[]): [string, ActivityItem[]][] {
  const midnight = new Date().setHours(0, 0, 0, 0);
  const groups = new Map<string, ActivityItem[]>();
  for (const item of items) {
    const at = parseTime(item.created_at).getTime();
    const name = at >= midnight ? 'Today' : at >= midnight - 6 * DAY ? 'This week' : 'Earlier';
    groups.set(name, [...(groups.get(name) ?? []), item]);
  }
  return [...groups];
}

function Loading() {
  return (
    <div role="status" aria-label="Loading activity">
      {['70%', '55%', '64%', '48%', '60%', '52%'].map((width) => (
        <div key={width} className="activity-row">
          <span className="bone" style={{ width: 40, height: 40, borderRadius: '50%' }} />
          <span style={{ display: 'grid', gap: 8, paddingTop: 4 }}>
            <span className="bone" style={{ width, height: 14 }} />
            <span className="bone" style={{ width: '45%', height: 14 }} />
          </span>
        </div>
      ))}
    </div>
  );
}

export function ActivityList({ filter, showAll }: { filter: ActivityFilter | null; showAll: ReactNode }) {
  const { data, isError, refetch, hasNextPage, isFetchingNextPage, isFetchNextPageError, fetchNextPage } = useActivity(filter);
  const openCompose = useComposeStore((s) => s.openCompose);
  const edge = useInfiniteScroll({
    enabled: !isFetchNextPageError,
    hasNextPage,
    isFetchingNextPage,
    onLoadMore: () => void fetchNextPage(),
  });

  if (!data) {
    if (!isError) return <Loading />;
    return (
      <Empty icon={<AlertTriangle size={26} />} title="Couldn't load activity">
        <button type="button" className="button is-solid" onClick={() => void refetch()}>
          Try again
        </button>
      </Empty>
    );
  }

  // A row that moved up while the next page loaded is in both pages.
  const items = [...new Map(data.pages.flatMap((page) => page.data).map((item) => [item.id, item])).values()];
  if (items.length === 0 && !hasNextPage) {
    if (filter) {
      return (
        <Empty title={NOTHING[filter][0]} text={NOTHING[filter][1]}>
          {showAll}
        </Empty>
      );
    }
    return (
      <Empty icon={<Bell size={26} />} title="No activity yet" text="When someone replies, follows or likes, it shows here.">
        <button type="button" className="button is-solid" onClick={openCompose}>
          Write a post
        </button>
      </Empty>
    );
  }

  return (
    <>
      {byAge(items).map(([name, group]) => (
        <section key={name} aria-label={name}>
          <h2 className="activity-age">{name}</h2>
          <ul>
            {group.map((item) => (
              <ActivityRow key={item.id} item={item} />
            ))}
          </ul>
        </section>
      ))}
      <div ref={edge} />
      {isFetchNextPageError && !isFetchingNextPage && (
        <p role="alert" className="list-note">
          Couldn&apos;t load more.{' '}
          <button type="button" className="link" onClick={() => void fetchNextPage()}>
            Try again
          </button>
        </p>
      )}
    </>
  );
}
