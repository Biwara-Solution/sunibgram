'use client';

import Link from 'next/link';
import { useSearchParams } from 'next/navigation';
import { EndlessList } from '@/components/shared/EndlessList';
import { PersonRow } from '@/components/shared/PersonRow';
import { Empty } from '@/components/ui/Empty';
import { useAccountAction } from '@/hooks/useAccountAction';
import { usePostList } from '@/hooks/usePostList';
import { getBlockedPeople } from '@/lib/services/blocks';
import type { FoundPage } from '@/lib/services/explore';
import type { Person } from '@/lib/services/follows';
import { getMutedPeople } from '@/lib/services/mutes';
import { offWhile } from '@/lib/offWhile';

const PATH = '/settings/blocked';
const LISTS = {
  block: {
    tab: 'Blocked',
    href: PATH,
    key: 'blocked-users',
    load: getBlockedPeople,
    undo: 'Unblock',
    empty: 'You have not blocked anyone',
    how: 'Block someone from the menu on their profile.',
  },
  mute: {
    tab: 'Muted',
    href: `${PATH}?tab=muted`,
    key: 'muted-users',
    load: getMutedPeople,
    undo: 'Unmute',
    empty: 'You have not muted anyone',
    how: 'Mute someone from the menu on their profile. They do not hear about it.',
  },
};
type Kind = keyof typeof LISTS;

export function BlockedAndMuted() {
  const kind: Kind = useSearchParams().get('tab') === 'muted' ? 'mute' : 'block';
  return (
    <>
      <nav className="tabs" aria-label="Blocked and muted">
        {(Object.keys(LISTS) as Kind[]).map((id) => (
          <Link key={id} replace scroll={false} href={LISTS[id].href} aria-current={kind === id ? 'page' : undefined}>
            {LISTS[id].tab}
          </Link>
        ))}
      </nav>
      <People key={kind} kind={kind} />
    </>
  );
}

function People({ kind }: { kind: Kind }) {
  const { key, load, empty, how } = LISTS[kind];
  const query = usePostList<FoundPage<Person>>([key, 'me'], load);
  return (
    <EndlessList
      query={query}
      className="people"
      id={(person) => person.user_id}
      row={(person) => <Row person={person} kind={kind} />}
      empty={<Empty title={empty} text={how} />}
    />
  );
}

function Row({ person, kind }: { person: Person; kind: Kind }) {
  const { act, isPending } = useAccountAction(person.user_id, person.username);
  const { undo } = LISTS[kind];
  return (
    <PersonRow
      userId={person.user_id}
      username={person.username}
      avatarUrl={person.avatar_url}
      faculty={person.faculty_name}
      isFollowing={false}
      text={person.name ?? ''}
      action={
        <button
          type="button"
          className="button is-small"
          aria-label={`${undo} ${person.username}`}
          {...offWhile(isPending)}
          onClick={() => act({ kind, on: false })}
        >
          {undo}
        </button>
      }
    />
  );
}
