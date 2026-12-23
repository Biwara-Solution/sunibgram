'use client';

import { PersonRow } from '@/components/shared/PersonRow';
import { AlertTriangle, Lock } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { usePeopleOf, type PeopleKind } from '@/hooks/usePeopleOf';
import { useInfiniteScroll } from '@/hooks/useInfiniteScroll';
import { ApiError } from '@/lib/api';
import type { FollowUser } from '@/lib/services/follows';

function relation({ is_following, follows_you, name, username }: FollowUser): string {
  if (follows_you) return is_following ? 'You follow each other' : 'Follows you';
  return name || username;
}

/** The followers of someone, or the people they follow. */
export function PeopleList({ userId, kind, empty }: { userId: number; kind: PeopleKind; empty: string }) {
  const { data, error, refetch, hasNextPage, isFetchingNextPage, fetchNextPage } = usePeopleOf(userId, kind);
  const edge = useInfiniteScroll({
    enabled: !!data && !error,
    hasNextPage,
    isFetchingNextPage,
    onLoadMore: () => void fetchNextPage(),
  });

  if (!data) {
    if (error instanceof ApiError && error.status === 403) {
      return <Empty icon={<Lock size={26} />} title="This account is private" text="Only their followers can see this list." />;
    }
    if (error) {
      return (
        <Empty icon={<AlertTriangle size={26} />} title="Couldn't load this list">
          <button type="button" className="button is-solid" onClick={() => void refetch()}>
            Try again
          </button>
        </Empty>
      );
    }
    return (
      <div role="status" aria-label="Loading people" className="people">
        {[130, 170, 110, 150, 120].map((width) => (
          <div key={width} className="person-row">
            <span className="bone" style={{ width: 36, height: 36, borderRadius: '50%' }} />
            <span className="bone" style={{ width, height: 14 }} />
          </div>
        ))}
      </div>
    );
  }

  const people = data.pages.flatMap((page) => page.data);
  if (people.length === 0) return <Empty title={empty} />;
  return (
    <>
      <ul className="people">
        {people.map((person) => (
          <li key={person.user_id}>
            <PersonRow
              userId={person.user_id}
              username={person.username}
              avatarUrl={person.avatar_url}
              faculty={person.faculty_name}
              isFollowing={person.is_following}
              text={relation(person)}
            />
          </li>
        ))}
      </ul>
      <div ref={edge} />
      {error && (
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
