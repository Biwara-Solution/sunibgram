'use client';

import { useState } from 'react';
import { AuthPage } from '@/components/auth/AuthPage';
import { PeopleLoading, PersonRow } from '@/components/shared/PersonRow';
import { Empty } from '@/components/ui/Empty';
import { Search } from '@/components/ui/icons';
import { useCompleteOnboarding } from '@/hooks/useCompleteOnboarding';
import { useDebouncedValue } from '@/hooks/useSearchShareUsers';
import { useOnboardingPeople } from '@/hooks/useExplore';
import { useMyProfile } from '@/hooks/useMyProfile';
import { useOnboardingStatus } from '@/hooks/useOnboardingStatus';
import { aboutPerson } from '@/lib/aboutPerson';
import { errorText } from '@/lib/errorText';
import { offWhile } from '@/lib/offWhile';

/** The first screen of a new account. The feed opens after a few follows, so it is not empty. */
export function FindPeople() {
  const [text, setText] = useState('');
  const query = useDebouncedValue(text.trim(), 300);
  const people = useOnboardingPeople(query);
  const status = useOnboardingStatus();
  const { data: me } = useMyProfile();
  const complete = useCompleteOnboarding();

  const needed = status.data?.requiredFollows;
  const done = status.data?.followingCount ?? 0;
  const left = needed === undefined ? undefined : Math.max(0, needed - done);

  const open = (label: string) => (
    <>
      {complete.isError && (
        <p role="alert" className="error-text">
          {errorText(complete.error, "Couldn't open your feed. Try again.")}
        </p>
      )}
      <button
        type="button"
        className="button is-solid"
        {...offWhile(left !== 0 || complete.isPending || complete.isSuccess)}
        onClick={() => complete.mutate()}
      >
        {label}
      </button>
    </>
  );

  if (needed === 0) {
    return (
      <AuthPage title="Find people to follow" text="Your feed shows what they post.">
        <Empty title="Nobody to suggest yet" text="You are one of the first here.">
          {open('Go to Home')}
        </Empty>
      </AuthPage>
    );
  }

  return (
    <AuthPage
      title="Find people to follow"
      text={
        needed === undefined
          ? 'Follow a few people so your feed is not empty.'
          : `Follow ${needed} ${needed === 1 ? 'person' : 'people'} so your feed is not empty. ${
              left ? `${done} done, ${left} to go.` : 'Done.'
            }`
      }
    >
      <progress className="auth-progress" aria-label="People followed" max={needed ?? 1} value={Math.min(done, needed ?? 0)} />
      <label className="search-field">
        <Search size={18} />
        <input
          type="search"
          aria-label="Search people"
          placeholder="Search people"
          value={text}
          onChange={(e) => setText(e.target.value)}
        />
      </label>
      {people.isError ? (
        <Empty title="Couldn't load people">
          <button type="button" className="button" onClick={() => void people.refetch()}>
            Try again
          </button>
        </Empty>
      ) : people.isPending ? (
        <PeopleLoading />
      ) : people.data.length === 0 ? (
        <Empty title={query ? 'Nobody found' : 'Nobody to suggest'} text={query ? 'Try another name.' : 'Search for a classmate.'} />
      ) : (
        <div className="people">
          {people.data.map((person) => (
            <PersonRow
              key={person.userId}
              userId={person.userId}
              username={person.username}
              avatarUrl={person.userProfilePic}
              faculty={person.faculty}
              isFollowing={person.isFollowing}
              text={aboutPerson(person, me?.faculty?.faculty_name)}
              noLink
            />
          ))}
        </div>
      )}
      <div className="auth-foot">
        {status.isError ? (
          <p role="alert" className="error-text">
            {errorText(status.error, "Couldn't count who you follow.")}{' '}
            <button type="button" onClick={() => void status.refetch()}>
              Try again
            </button>
          </p>
        ) : (
          open(left ? `Follow ${left} more to continue` : 'Open my feed')
        )}
      </div>
    </AuthPage>
  );
}
