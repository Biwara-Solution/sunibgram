'use client';

import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useState } from 'react';
import { DialogShell } from '@/components/ui/Modal';
import { CalendarDays, Flag, MessageSquare, Search, User } from '@/components/ui/icons';

const PLACES = [
  { href: '/admin/users', label: 'Users', icon: User },
  { href: '/admin/reports', label: 'Reports', icon: Flag },
  { href: '/admin/events', label: 'Events', icon: CalendarDays },
  { href: '/admin/feedback', label: 'Feedback', icon: MessageSquare },
];

/** Ctrl K. Without words it goes to a list, with words it searches in one. */
export function SearchWindow({ onClose }: { onClose: () => void }) {
  const router = useRouter();
  const [text, setText] = useState('');
  const words = text.trim();
  const to = (href: string) => (words ? `${href}?q=${encodeURIComponent(words)}` : href);

  return (
    <DialogShell label="Search" className="dialog adm-find" width={576} onClose={onClose}>
      <form
        role="search"
        onSubmit={(e) => {
          e.preventDefault();
          if (!words) return;
          router.push(to(PLACES[0].href));
          onClose();
        }}
      >
        <Search size={17} />
        <input
          data-autofocus
          value={text}
          maxLength={100}
          autoComplete="off"
          autoCapitalize="none"
          enterKeyHint="search"
          aria-label="Search users, reports, events"
          placeholder="Search users, reports, events"
          onChange={(e) => setText(e.target.value)}
        />
        <button type="button" className="button is-plain" onClick={onClose}>
          Close
        </button>
      </form>
      <h2>{words ? 'Search in' : 'Go to'}</h2>
      <ul>
        {PLACES.map(({ href, label, icon: Icon }) => (
          <li key={href}>
            <Link href={to(href)} className="adm-link" onClick={onClose}>
              <Icon size={17} />
              <span className="truncate">{words ? `${label}: ${words}` : label}</span>
            </Link>
          </li>
        ))}
      </ul>
    </DialogShell>
  );
}
