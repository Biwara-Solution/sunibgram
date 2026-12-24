'use client';

import type { ReactNode } from 'react';
import Link from 'next/link';
import { CommunityRow } from '@/components/community/CommunityRow';
import { CampusEventRow } from '@/components/events/CampusEventRow';
import { PostList } from '@/components/feed/PostList';
import { FoundWords } from '@/components/post/PostParts';
import { PostSkeletons } from '@/components/post/PostSkeleton';
import { EndlessList } from '@/components/shared/EndlessList';
import { PersonRow } from '@/components/shared/PersonRow';
import { AlertTriangle } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { useFoundCommunities } from '@/hooks/useCommunities';
import type { usePostList } from '@/hooks/usePostList';
import { useFoundEvents } from '@/hooks/useEvents';
import { useFoundPeople, useFoundPosts } from '@/hooks/useSearch';
import { aboutPerson } from '@/lib/aboutPerson';
import type { ExplorePerson, FoundPage, PostFilters } from '@/lib/services/explore';

const nothing = (q: string) => <Empty title={`Nothing for "${q}"`} text="Check the spelling, or try a shorter word." />;

function Failed({ onRetry }: { onRetry: () => void }) {
  return (
    <Empty icon={<AlertTriangle size={26} />} title="Couldn't search" text="Your words are still here.">
      <button type="button" className="button is-solid" onClick={onRetry}>
        Search again
      </button>
    </Empty>
  );
}

function Person({ person, q }: { person: ExplorePerson; q: string }) {
  const has = (text: string) => text.toLowerCase().includes(q.replace(/^@/, '').toLowerCase());
  return (
    <PersonRow
      userId={person.userId}
      username={person.username}
      avatarUrl={person.userProfilePic}
      faculty={person.faculty}
      isFollowing={person.isFollowing}
      // Someone found by their real name shows it, or the row looks wrong.
      text={has(person.name) && !has(person.username) ? person.name : aboutPerson(person)}
    />
  );
}

interface FoundProps<T> {
  q: string;
  query: ReturnType<typeof usePostList<FoundPage<T>>>;
  className?: string;
  id: (item: T) => string | number;
  row: (item: T) => ReactNode;
}

function Found<T>({ q, query, className, id, row }: FoundProps<T>) {
  return (
    <EndlessList
      query={query}
      className={className}
      id={id}
      row={row}
      empty={nothing(q)}
      failed={<Failed onRetry={() => void query.refetch()} />}
    />
  );
}

interface FoundPostsProps {
  sort: 'top' | 'latest';
  q: string;
  filters: PostFilters;
}

export function Posts({ sort, q, filters }: FoundPostsProps) {
  const query = useFoundPosts(sort, q, filters);
  const isFiltered = Object.keys(filters).length > 0;
  return (
    <FoundWords value={q}>
      <PostList
        query={query}
        name={`search:${sort}:${q}:${JSON.stringify(filters)}`}
        seenIn="search"
        empty={isFiltered ? <Empty title={`Nothing for "${q}"`} text="No post fits these filters. Clear them to see more." /> : nothing(q)}
        failed={<Failed onRetry={() => void query.refetch()} />}
      />
    </FoundWords>
  );
}

/** The first few people, then the posts with the most reactions. */
export function Top({ q }: { q: string }) {
  const people = useFoundPeople(q);
  // The posts wait for the people above them, so nothing jumps.
  if (people.isLoading) return <PostSkeletons />;
  const all = people.data?.pages[0].data ?? [];
  return (
    <>
      {all.length > 0 && (
        <section>
          <header className="search-title">
            <h2>People</h2>
            {all.length > 3 && (
              <Link replace scroll={false} href={`/explore?q=${encodeURIComponent(q)}&tab=people`} className="button is-plain is-small">
                See all people
              </Link>
            )}
          </header>
          <ul className="people">
            {all.slice(0, 3).map((person) => (
              <li key={person.userId}>
                <Person person={person} q={q} />
              </li>
            ))}
          </ul>
          <h2 className="search-title">Posts</h2>
        </section>
      )}
      <Posts sort="top" q={q} filters={{}} />
    </>
  );
}

export function People({ q }: { q: string }) {
  return (
    <Found q={q} query={useFoundPeople(q)} className="people" id={(p) => p.userId} row={(p) => <Person person={p} q={q} />} />
  );
}

export function Communities({ q }: { q: string }) {
  return <Found q={q} query={useFoundCommunities(q)} id={(c) => c.community_id} row={(c) => <CommunityRow community={c} />} />;
}

export function Events({ q }: { q: string }) {
  return <Found q={q} query={useFoundEvents(q)} id={(e) => e.id} row={(e) => <CampusEventRow event={e} />} />;
}
