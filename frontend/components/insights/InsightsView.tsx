'use client';

import Link from 'next/link';
import { useState } from 'react';
import { Empty } from '@/components/ui/Empty';
import { useInsights } from '@/hooks/useInsights';
import { decodeMentionsForEditing } from '@/lib/mentions';
import type { Insights, ViewPlace } from '@/lib/services/insights';
import { timeAgo } from '@/lib/utils';
import { useComposeStore } from '@/stores/composeStore';
import { exact, InsightsFailed, InsightsLoading, NumberList, NumberRow, since } from './parts';

const PERIODS = [30, 7, 90];

const PLACES: { place: ViewPlace; label: string; text?: string; always?: boolean }[] = [
  { place: 'for_you', label: 'For you', always: true },
  { place: 'following', label: 'Following', always: true },
  { place: 'profile', label: 'Your profile', always: true },
  { place: 'search', label: 'Search', always: true },
  { place: 'faculty', label: 'Faculty feed' },
  { place: 'other', label: 'Other places', text: 'Communities, events, own feeds and the page of a post' },
];

function change({ views, views_before: before, counted_since }: Insights, days: number): string | null {
  if (counted_since) return since(counted_since);
  if (before === null) return null;
  const more = views - before;
  if (more === 0) return `The same as the ${days} days before`;
  return `${exact(Math.abs(more))} ${more > 0 ? 'more' : 'fewer'} than the ${days} days before`;
}

export function InsightsView() {
  const [days, setDays] = useState(PERIODS[0]);
  const { data, isError, isPlaceholderData, refetch } = useInsights(days);
  const openCompose = useComposeStore((s) => s.openCompose);

  if (data && !data.has_posts) {
    return (
      <Empty title="No views yet" text="Numbers show after your first post.">
        <button type="button" className="button is-solid" onClick={() => openCompose()}>
          Write a post
        </button>
      </Empty>
    );
  }
  return (
    <>
      <div className="insight-top">
        <p>Only you see this.</p>
        <label>
          Show
          <select value={days} onChange={(e) => setDays(Number(e.target.value))}>
            {PERIODS.map((n) => (
              <option key={n} value={n}>
                Last {n} days
              </option>
            ))}
          </select>
        </label>
      </div>
      {/* The numbers of the other period must not stand under the new one. */}
      {data && !isPlaceholderData ? (
        <Numbers data={data} days={days} />
      ) : isError ? (
        <InsightsFailed onRetry={() => void refetch()} />
      ) : (
        <InsightsLoading />
      )}
    </>
  );
}

function Numbers({ data, days }: { data: Insights; days: number }) {
  const compared = change(data, days);
  return (
    <>
      <div className="insight-views">
        <p>Views on your posts</p>
        <b>{exact(data.views)}</b>
        {compared && <p>{compared}</p>}
      </div>
      <NumberList>
        <NumberRow label="Replies" text="People who answered" value={data.repliers} />
        <NumberRow label="Likes" value={data.likes} />
        <NumberRow label="Reposts and quotes" value={data.reposts} />
        <NumberRow label="New followers" value={data.new_followers} />
      </NumberList>
      {data.most_viewed.length > 0 && (
        <section>
          <h2 className="search-title">Most viewed</h2>
          <ol className="insight-posts">
            {data.most_viewed.map((post, i) => (
              <li key={post.id}>
                <Link href={`/insights/${post.id}`}>
                  <b aria-hidden="true">{i + 1}</b>
                  <span>
                    <span className="insight-text">{decodeMentionsForEditing(post.content).text.trim() || 'A post without text'}</span>
                    {timeAgo(post.created_at)}
                  </span>
                  <span>
                    <b>{exact(post.views)}</b> {post.views === 1 ? 'view' : 'views'}
                  </span>
                </Link>
              </li>
            ))}
          </ol>
        </section>
      )}
      <section>
        <h2 className="search-title">Where people found you</h2>
        <NumberList>
          {PLACES.map(({ place, label, text, always }) => {
            const views = data.places[place] ?? 0;
            return always || views > 0 ? <NumberRow key={place} label={label} text={text} value={views} /> : null;
          })}
        </NumberList>
      </section>
    </>
  );
}
