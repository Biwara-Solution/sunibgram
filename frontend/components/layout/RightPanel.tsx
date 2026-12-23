'use client';

import Link from 'next/link';
import { usePathname, useRouter } from 'next/navigation';
import { useState } from 'react';
import { Search } from '@/components/ui/icons';
import { EventRow } from '@/components/events/EventRow';
import { AuthorCard } from '@/components/profile/AuthorCard';
import { PersonRow } from '@/components/shared/PersonRow';
import { useTrendingEvents } from '@/hooks/useEventsFeed';
import { useSuggestedPeoplePreview } from '@/hooks/useExplore';
import { useMediaQuery } from '@/hooks/useMediaQuery';
import { useMyProfile } from '@/hooks/useMyProfile';
import type { ExplorePerson } from '@/lib/services/explore';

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

function reason({ mutualCount, faculty, name }: ExplorePerson, myFaculty?: string): string {
  if (mutualCount === 1) return '1 person you follow follows them';
  if (mutualCount > 1) return `${mutualCount} people you follow follow them`;
  return faculty && faculty === myFaculty ? 'In your faculty' : name;
}

function Panel() {
  const router = useRouter();
  const postId = Number(/^\/thread\/(\d+)/.exec(usePathname())?.[1]);
  const { data: me } = useMyProfile();
  const people = useSuggestedPeoplePreview().data ?? [];
  const { data: events = [] } = useTrendingEvents();
  const [openedAt] = useState(Date.now);
  const thisWeek = events.filter((e) => e.startTime && new Date(e.startTime).getTime() < openedAt + WEEK_MS);

  return (
    <aside className="right-panel" aria-label="People and events">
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
      {postId > 0 && <AuthorCard key={postId} postId={postId} />}
      {people.length > 0 && (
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
              text={reason(person, me?.faculty?.faculty_name)}
            />
          ))}
        </section>
      )}
      {thisWeek.length > 0 && (
        <section>
          <h2>On campus this week</h2>
          {thisWeek.map((event) => (
            <EventRow key={event.id} event={event} />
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
