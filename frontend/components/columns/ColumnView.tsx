'use client';

import Link from 'next/link';
import { ActivityList } from '@/components/activity/ActivityList';
import { InsightsView } from '@/components/insights/InsightsView';
import { PostSkeletons } from '@/components/post/PostSkeleton';
import { ArrowLeft, ArrowRight, Check, Clock, MoreHorizontal, X } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { useActivityVisit } from '@/hooks/useActivity';
import { useMyProfile } from '@/hooks/useMyProfile';
import type { Column } from '@/stores/columnsStore';
import { canBeLive, ColumnPosts } from './ColumnPosts';

const PAGES = {
  'for-you': ['For you', '/'],
  following: ['Following', '/following'],
  activity: ['Activity', '/notifications'],
  faculty: ['My faculty', '/faculty'],
  saved: ['Saved', '/bookmarks'],
  liked: ['Liked', '/liked'],
  insights: ['Insights', '/insights'],
} as const;

/** What a column is called, and the page with the same posts. */
export function pageOf({ kind, value = '', name = '' }: Column): readonly [title: string, href: string] {
  if (kind === 'feed') return [name, `/feeds/${value}`];
  if (kind === 'profile') return [name, `/profile/${value}`];
  if (kind === 'search') return [`"${value}"`, `/explore?q=${encodeURIComponent(value)}&tab=newest`];
  return PAGES[kind];
}

function ActivityColumn() {
  useActivityVisit();
  return <ActivityList filter={null} showAll={null} />;
}

interface ColumnViewProps {
  column: Column;
  isFirst: boolean;
  isLast: boolean;
  onMove: (step: 1 | -1) => void;
  onLive: () => void;
  onRemove: () => void;
}

export function ColumnView({ column, isFirst, isLast, onMove, onLive, onRemove }: ColumnViewProps) {
  const { kind, value = '', live = false } = column;
  const [title, href] = pageOf(column);
  const { data: me, isError: meFailed, refetch: loadMe } = useMyProfile();
  const facultyId = me?.faculty?.faculty_id ?? 0;

  return (
    <section aria-label={title}>
      <header>
        <h2 className="truncate">
          <Link href={href} className="link">
            {title}
          </Link>
        </h2>
        <Menu
          label={`Options for ${title}`}
          trigger={(props) => (
            <button {...props} className="icon-button" aria-label={`Options for ${title}`}>
              <MoreHorizontal size={20} />
            </button>
          )}
        >
          {!isFirst && (
            <MenuItem icon={<ArrowLeft size={19} />} onSelect={() => onMove(-1)}>
              Move left
            </MenuItem>
          )}
          {!isLast && (
            <MenuItem icon={<ArrowRight size={19} />} onSelect={() => onMove(1)}>
              Move right
            </MenuItem>
          )}
          {canBeLive(kind) && (
            <MenuItem role="menuitemcheckbox" checked={live} icon={live ? <Check size={19} /> : <Clock size={19} />} onSelect={onLive}>
              Update by itself
            </MenuItem>
          )}
          {(!isFirst || !isLast || canBeLive(kind)) && <hr />}
          <MenuItem danger icon={<X size={19} />} onSelect={onRemove}>
            Remove column
          </MenuItem>
        </Menu>
      </header>
      <div className="board-scroll">
        {kind === 'activity' ? (
          <ActivityColumn />
        ) : kind === 'insights' ? (
          <InsightsView />
        ) : kind === 'faculty' && !facultyId ? (
          me ? (
            <Empty title="Your account has no faculty" text="An admin can add it. Send us feedback from the menu." />
          ) : meFailed ? (
            <Empty title="Couldn't load this column">
              <button type="button" className="button is-solid" onClick={() => void loadMe()}>
                Try again
              </button>
            </Empty>
          ) : (
            <PostSkeletons />
          )
        ) : (
          <ColumnPosts kind={kind} value={value} name={title} live={live} facultyId={facultyId} onRemove={onRemove} />
        )}
      </div>
    </section>
  );
}
