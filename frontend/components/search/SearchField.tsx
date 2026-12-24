'use client';

import { useEffect, useRef, useState, type ReactNode } from 'react';
import { PersonRow } from '@/components/shared/PersonRow';
import { ChevronRight, Clock, Search, X } from '@/components/ui/icons';
import { usePeopleHints } from '@/hooks/useSearch';
import { useDebouncedValue } from '@/hooks/useSearchShareUsers';
import { aboutPerson } from '@/lib/aboutPerson';
import { addRecentSearch, getRecentSearches, saveRecentSearches } from '@/lib/searchHistory';
import { useAuthStore } from '@/stores/authStore';

interface SearchFieldProps {
  /** What the page shows results for now. */
  q: string;
  onSearch: (words: string) => void;
  /** The page under the field. Hints and earlier searches take its place while the reader types. */
  children: ReactNode;
}

export function SearchField({ q, onSearch, children }: SearchFieldProps) {
  const box = useRef<HTMLDivElement>(null);
  const input = useRef<HTMLInputElement>(null);
  const myId = useAuthStore((s) => s.user?.id);
  const [open, setOpen] = useState(false);
  const [recent, setRecent] = useState<string[]>([]);
  const [text, setText] = useState(q);
  const [shown, setShown] = useState(q);
  if (shown !== q) {
    setShown(q);
    setText(q);
  }
  const words = text.trim();

  const show = () => {
    setRecent(getRecentSearches(myId));
    setOpen(true);
  };
  const search = (next: string) => {
    if (next) addRecentSearch(myId, next);
    setText(next);
    setOpen(false);
    // On a phone this also closes the keyboard, so the results are in view.
    input.current?.blur();
    if (next !== q) onSearch(next);
  };
  const keep = (next: string[]) => {
    saveRecentSearches(myId, next);
    setRecent(next);
    input.current?.focus();
  };

  useEffect(() => {
    if (!open) return;
    const close = (e: Event) => {
      if (!box.current?.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener('pointerdown', close);
    document.addEventListener('focusin', close);
    return () => {
      document.removeEventListener('pointerdown', close);
      document.removeEventListener('focusin', close);
    };
  }, [open]);

  let panel: ReactNode = null;
  if (open && words && words !== q) {
    panel = <Hints words={words} onSearch={search} />;
  } else if (open && !words && recent.length > 0) {
    panel = (
      <section aria-label="Recent searches">
        <header className="search-title">
          <h2>Recent</h2>
          <button type="button" className="button is-plain is-small" onClick={() => keep([])}>
            Clear all
          </button>
        </header>
        <ul>
          {recent.map((word) => (
            <li key={word} className="recent-row">
              <button type="button" onClick={() => search(word)}>
                <Clock size={18} />
                <span className="truncate">{word}</span>
              </button>
              <button
                type="button"
                className="icon-button"
                aria-label={`Remove ${word}`}
                onClick={() => keep(recent.filter((other) => other !== word))}
              >
                <X size={18} />
              </button>
            </li>
          ))}
        </ul>
        <p className="list-note">Only you can see these.</p>
      </section>
    );
  }

  return (
    <div
      ref={box}
      onKeyDown={(e) => {
        if (e.key !== 'Escape' || !panel) return;
        setOpen(false);
        input.current?.focus();
      }}
    >
      <form
        role="search"
        className="search-form"
        onSubmit={(e) => {
          e.preventDefault();
          if (words) search(words);
        }}
      >
        <label className="search-field">
          <Search size={20} />
          <input
            ref={input}
            value={text}
            type="text"
            inputMode="search"
            enterKeyHint="search"
            aria-label="Search"
            placeholder="Search people, posts and communities"
            autoComplete="off"
            autoCapitalize="none"
            maxLength={100}
            onFocus={show}
            onClick={show}
            onChange={(e) => {
              setText(e.target.value);
              show();
            }}
          />
        </label>
        {text && (
          <button
            type="button"
            className="icon-button"
            aria-label="Clear search"
            onClick={() => {
              setText('');
              if (q) onSearch('');
              input.current?.focus();
            }}
          >
            <X size={18} />
          </button>
        )}
      </form>
      {panel ?? children}
    </div>
  );
}

function Hints({ words, onSearch }: { words: string; onSearch: (words: string) => void }) {
  const { data } = usePeopleHints(useDebouncedValue(words, 200));
  return (
    <section aria-label="Suggestions">
      <ul className="people">
        {data?.data.map((person) => (
          <li key={person.userId}>
            <PersonRow
              userId={person.userId}
              username={person.username}
              avatarUrl={person.userProfilePic}
              faculty={person.faculty}
              isFollowing={person.isFollowing}
              text={aboutPerson(person)}
            />
          </li>
        ))}
      </ul>
      <button type="button" className="topic-row" onClick={() => onSearch(words)}>
        <span>
          <b className="truncate">{words}</b>
          Search posts for this word
        </span>
        <ChevronRight size={18} />
      </button>
    </section>
  );
}
