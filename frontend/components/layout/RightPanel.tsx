'use client';

import Link from 'next/link';
import { usePathname, useRouter } from 'next/navigation';
import { useState } from 'react';
import { Search } from '@/components/ui/icons';
import { EventRow } from '@/components/events/EventRow';
import { AuthorCard } from '@/components/profile/AuthorCard';
import { PersonRow } from '@/components/shared/PersonRow';
import { useNextEvents } from '@/hooks/useEvents';
import { useSuggestedPeoplePreview } from '@/hooks/useExplore';
import { useMediaQuery } from '@/hooks/useMediaQuery';
import { useMyProfile } from '@/hooks/useMyProfile';
import { aboutPerson } from '@/lib/aboutPerson';
import { parseTime } from '@/lib/utils';

const WEEK_MS = 7 * 24 * 60 * 60 * 1000;

const LINKS = [
  { label: 'About', href: '/about' },
  { label: 'How the feed works', href: '/about/algorithm' },
  { label: 'Privacy', href: '/about/privacy' },
  { label: 'Terms', href: '/about/terms' },
];

/** Loads nothing while the window is too narrow to show it. */
export function RightPanel() {
  const fits = useMediaQuery('(min-width: 1160px)');
  return fits ? <Panel /> : null;
}

function PeopleYouMayKnow() {
  const { data: me } = useMyProfile();
  const { data: people = [] } = useSuggestedPeoplePreview();
  if (people.length === 0) return null;
  return (
    <section>
      <h2>People you may know</h2>
      {people.map((person) => (
        <PersonRow
          key={person.userId}
          userId={person.userId}
          username={person.username}
          avatarUrl={person.userProfilePic}
          faculty={person.faculty}
          isFollowing={person.isFollowing}
          text={aboutPerson(person, me?.faculty?.faculty_name)}
        />
      ))}
    </section>
  );
}

function Panel() {
  const router = useRouter();
  const path = usePathname();
  const postId = Number(/^\/thread\/(\d+)/.exec(path)?.[1]);
  // The search page has its own field and shows the same people.
  const isSearch = path === '/explore';
  const { data: events = [] } = useNextEvents();
  const [openedAt] = useState(Date.now);
  const thisWeek = events.filter((e) => parseTime(e.start_time.slice(0, 16)).getTime() < openedAt + WEEK_MS);

  return (
    <aside className="right-panel" aria-label="People and events">
      {!isSearch && (
        <form
          role="search"
          onSubmit={(e) => {
            e.preventDefault();
            const q = String(new FormData(e.currentTarget).get('q')).trim();
            router.push(q ? `/explore?q=${encodeURIComponent(q)}` : '/explore');
          }}
        >
          <label className="search-field">
            <Search size={19} />
            <input name="q" aria-label="Search Sunibgram" placeholder="Search" autoComplete="off" />
          </label>
        </form>
      )}
      {postId > 0 && <AuthorCard key={postId} postId={postId} />}
      {!isSearch && <PeopleYouMayKnow />}
      {thisWeek.length > 0 && (
        <section>
          <h2>On campus this week</h2>
          {thisWeek.map((event) => (
            <EventRow key={event.id} event={event} href={`/events/${event.id}`} />
          ))}
        </section>
      )}
      <p style={{ marginTop: 26, color: 'var(--ter)', fontSize: 12.5, lineHeight: '19px' }}>
        {LINKS.map((link, i) => (
          <span key={link.href}>
            {i > 0 && ', '}
            <Link href={link.href} className="link">
              {link.label}
            </Link>
          </span>
        ))}
      </p>
    </aside>
  );
}
