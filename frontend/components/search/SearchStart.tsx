'use client';

import Link from 'next/link';
import { PeopleLoading, PersonRow } from '@/components/shared/PersonRow';
import { AlertTriangle, ChevronRight, Search } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { useSuggestedPeople } from '@/hooks/useExplore';
import { useMyProfile } from '@/hooks/useMyProfile';
import { useTopics } from '@/hooks/useSearch';
import { aboutPerson } from '@/lib/aboutPerson';

/** The search page before anyone typed. */
export function SearchStart() {
  const { data: me } = useMyProfile();
  const people = useSuggestedPeople(5);
  const topics = useTopics();

  if (people.isLoading) {
    return (
      <>
        <h2 className="search-title">People you may know</h2>
        <PeopleLoading />
      </>
    );
  }
  const found = topics.data?.data ?? [];
  if (!people.data?.length && !found.length) {
    if (topics.isLoading) return null;
    if (people.isError || topics.isError) {
      return (
        <Empty icon={<AlertTriangle size={26} />} title="Couldn't load suggestions" text="You can still search.">
          <button
            type="button"
            className="button is-solid"
            onClick={() => {
              void people.refetch();
              void topics.refetch();
            }}
          >
            Try again
          </button>
        </Empty>
      );
    }
    return <Empty icon={<Search size={26} />} title="Search Sunibgram" text="Find people, posts, communities and events on campus." />;
  }

  return (
    <>
      {!!people.data?.length && (
        <section>
          <h2 className="search-title">People you may know</h2>
          <ul className="people">
            {people.data.map((person) => (
              <li key={person.userId}>
                <PersonRow
                  userId={person.userId}
                  username={person.username}
                  avatarUrl={person.userProfilePic}
                  faculty={person.faculty}
                  isFollowing={person.isFollowing}
                  text={aboutPerson(person, me?.faculty?.faculty_name)}
                />
              </li>
            ))}
          </ul>
        </section>
      )}
      {found.length > 0 && (
        <section>
          <h2 className="search-title">Talked about on campus {topics.data?.days === 1 ? 'today' : 'this week'}</h2>
          <ul>
            {found.map(({ name, posts, faculty }) => (
              <li key={name}>
                <Link href={`/explore?q=${encodeURIComponent(`#${name}`)}`} className="topic-row">
                  <span>
                    <b className="truncate">#{name}</b>
                    {posts} posts{faculty && `, mostly ${faculty}`}
                  </span>
                  <ChevronRight size={18} />
                </Link>
              </li>
            ))}
          </ul>
        </section>
      )}
    </>
  );
}
