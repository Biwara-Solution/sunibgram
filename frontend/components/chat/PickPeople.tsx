'use client';

import { useState } from 'react';
import { Avatar } from '@/components/shared/Avatar';
import { FacultyTag } from '@/components/shared/FacultyTag';
import { PeopleLoading } from '@/components/shared/PersonRow';
import { useCommunityPeople } from '@/hooks/useCommunities';
import { usePeopleOf } from '@/hooks/usePeopleOf';
import { useFoundPeople } from '@/hooks/useSearch';
import { useDebouncedValue } from '@/hooks/useSearchShareUsers';
import { useAuthStore } from '@/stores/authStore';
import { offWhile } from '@/lib/offWhile';

export interface Person {
  id: number;
  username: string;
  avatarUrl?: string | null;
  faculty?: string;
}

interface PickPeopleProps {
  label?: string;
  /** Shows only this many people until the reader asks for more. */
  first?: number;
  chosen: Person[];
  onChange: (chosen: Person[]) => void;
  /** People who are in the group already. */
  leaveOut?: number[];
  /** Starts with the members of this community. A private one shows nobody else. */
  community?: { id: number; isPrivate: boolean };
}

/** A search field and the people to choose. It starts with those the reader follows, or with a community. */
export function PickPeople({ label = 'To', first, chosen, onChange, leaveOut = [], community }: PickPeopleProps) {
  const myId = useAuthStore((s) => s.user?.id) ?? 0;
  const [text, setText] = useState('');
  const [short, setShort] = useState(!!first);
  const words = useDebouncedValue(text.trim(), 200);
  const following = usePeopleOf(community ? 0 : myId, 'following');
  const inCommunity = !!community && (community.isPrivate || !words);
  const members = useCommunityPeople(inCommunity ? community.id : 0, undefined, words);
  const found = useFoundPeople(inCommunity ? '' : words);

  const query = inCommunity ? members : words ? found : following;
  const people: Person[] = inCommunity
    ? (members.data?.pages.flatMap((p) => p.data) ?? []).map((p) => ({
        id: p.user_id, username: p.username, avatarUrl: p.avatar_url, faculty: p.faculty,
      }))
    : words
    ? (found.data?.pages.flatMap((p) => p.data) ?? []).map((p) => ({
        id: p.userId, username: p.username, avatarUrl: p.userProfilePic, faculty: p.faculty,
      }))
    : (following.data?.pages.flatMap((p) => p.data) ?? []).map((p) => ({
        id: p.user_id, username: p.username, avatarUrl: p.avatar_url, faculty: p.faculty_name,
      }));
  const isChosen = (person: Person) => chosen.some((c) => c.id === person.id);
  // Chosen people stay in reach when the search shows others.
  const all = [...chosen.filter((c) => !people.some((p) => p.id === c.id)), ...people].filter(
    (p) => p.id !== myId && !leaveOut.includes(p.id),
  );
  const shown = short ? all.filter((p, i) => i < first! || isChosen(p)) : all;

  return (
    <div className="pick-people">
      <label className="field">
        {label}
        <input
          data-autofocus
          type="search"
          autoComplete="off"
          placeholder="Name or username"
          value={text}
          onChange={(e) => setText(e.target.value)}
        />
      </label>
      {shown.map((person) => (
        <label key={person.id} className="pick-row">
          <Avatar username={person.username} avatarUrl={person.avatarUrl} size={36} />
          <span className="truncate">{person.username}</span>
          <FacultyTag name={person.faculty} />
          <input
            type="checkbox"
            checked={isChosen(person)}
            onChange={() =>
              onChange(isChosen(person) ? chosen.filter((c) => c.id !== person.id) : [...chosen, person])
            }
          />
        </label>
      ))}
      {query.isLoading ? (
        <PeopleLoading />
      ) : query.isError ? (
        <p role="alert" className="error-text">
          Couldn&apos;t load people.{' '}
          <button type="button" onClick={() => void query.refetch()}>
            Try again
          </button>
        </p>
      ) : (
        shown.length === 0 && (
          <p role="status" className="pick-note">
            {words ? 'No one with that name' : 'Search for someone by name or username.'}
          </p>
        )
      )}
      {(shown.length < all.length || query.hasNextPage) && (
        <button
          type="button"
          className="button is-small"
          {...offWhile(query.isFetchingNextPage)}
          onClick={() => (shown.length < all.length ? setShort(false) : void query.fetchNextPage())}
        >
          Show more
        </button>
      )}
    </div>
  );
}
