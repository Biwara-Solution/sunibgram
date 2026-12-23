'use client';

import { useEffect, useRef, useState } from 'react';
import { useRouter } from 'next/navigation';
import { Search, X, ArrowLeft } from '@/components/ui/icons';
import { Avatar } from '@/components/shared/Avatar';
import { useExploreSearch } from '@/hooks/useExplore';
import type { ExploreUser } from '@/lib/services/explore';
import { useAuthStore } from '@/stores/authStore';
import {
  getRecentSearches,
  addRecentQuery,
  addRecentUser,
  removeRecentSearch,
  clearRecentSearches,
  recentKey,
  type RecentSearch,
} from '@/lib/searchHistory';

interface ExploreSearchBarProps {
  value: string;
  onChange: (value: string) => void;
  /** Commit a search query (click suggestion / Enter / "Search for X"). */
  onSubmit: (query: string) => void;
  placeholder?: string;
}

export function ExploreSearchBar({ value, onChange, onSubmit, placeholder = 'Search' }: ExploreSearchBarProps) {
  const router = useRouter();
  const inputRef = useRef<HTMLInputElement>(null);
  const userId = useAuthStore((s) => s.user?.id ?? null);

  const [open, setOpen] = useState(false);
  const [debouncedQ, setDebouncedQ] = useState('');
  const [recent, setRecent] = useState<RecentSearch[]>([]);

  useEffect(() => {
    const t = setTimeout(() => setDebouncedQ(value.trim()), 300);
    return () => clearTimeout(t);
  }, [value]);

  const { data, isLoading } = useExploreSearch(debouncedQ);
  const users = data?.users.slice(0, 6) ?? [];

  const trimmed = value.trim();
  const showResults = open && trimmed.length > 0;
  const showRecent = open && trimmed.length === 0 && recent.length > 0;
  const showDropdown = showResults || showRecent;

  function refreshRecent() {
    setRecent(getRecentSearches(userId));
  }

  function commit(q: string) {
    const v = q.trim();
    if (!v) return;
    addRecentQuery(userId, v);
    refreshRecent();
    setOpen(false);
    inputRef.current?.blur();
    onSubmit(v);
  }

  function openUser(user: { userId: number; username: string; name: string; profile: string }) {
    addRecentUser(userId, user);
    refreshRecent();
    setOpen(false);
    router.push(`/profile/${user.userId}`);
  }

  const inputRow: React.CSSProperties = {
    display: 'flex',
    alignItems: 'center',
    gap: 8,
    width: '100%',
    background: 'var(--raise)',
    border: open ? '1.5px solid var(--link)' : '1px solid var(--line)',
    borderRadius: 8,
    padding: open ? '7.5px 13.5px' : '8px 14px',
    transition: 'border-color 0.15s',
  };

  const row: React.CSSProperties = {
    display: 'flex',
    alignItems: 'center',
    gap: 12,
    width: '100%',
    padding: '11px 16px',
    background: 'transparent',
    border: 'none',
    cursor: 'pointer',
    textAlign: 'left',
    fontFamily: 'inherit',
  };

  const removeBtn: React.CSSProperties = {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    background: 'transparent',
    border: 'none',
    borderRadius: '50%',
    cursor: 'pointer',
    color: 'var(--link)',
    flexShrink: 0,
    padding: 4,
    marginRight: -4,
    transition: 'background 0.12s ease',
  };

  function closeBar() {
    setOpen(false);
    inputRef.current?.blur();
  }

  function handleChange(v: string) {
    onChange(v);
    if (v.trim() === '') onSubmit('');
  }

  return (
    <div style={{ position: 'relative', flex: 1 }}>
      {/* Row: back arrow floats left (when focused); the pill is centered and capped narrower */}
      <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'center', position: 'relative' }}>
      {open && (
        <button
          type="button"
          aria-label="Back"
          onMouseDown={closeBar}
          onMouseEnter={(e) => { e.currentTarget.style.background = 'var(--hover)'; }}
          onMouseLeave={(e) => { e.currentTarget.style.background = 'transparent'; }}
          style={{
            position: 'absolute',
            left: 0,
            top: '50%',
            transform: 'translateY(-50%)',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            background: 'transparent',
            border: 'none',
            borderRadius: '50%',
            cursor: 'pointer',
            color: 'var(--text)',
            padding: 6,
            marginLeft: -6,
            zIndex: 1,
            transition: 'background 0.12s ease',
          }}
        >
          <ArrowLeft size={20} />
        </button>
      )}
      {/* Pill wrapper — full width normally; capped narrower when focused (anchors the dropdown) */}
      <div style={{ position: 'relative', minWidth: 0, flex: open ? '0 1 520px' : '0 1 600px' }}>
      {/* Input — full-width pill normally; shrinks when the back arrow shows */}
      <div style={inputRow}>
        <Search size={15} style={{ color: 'var(--ter)', flexShrink: 0 }} />
        <input
          ref={inputRef}
          type="text"
          value={value}
          onChange={(e) => handleChange(e.target.value)}
          onFocus={() => { refreshRecent(); setOpen(true); }}
          onBlur={() => setTimeout(() => setOpen(false), 150)}
          onKeyDown={(e) => { if (e.key === 'Enter' && trimmed) commit(value); }}
          placeholder={placeholder}
          style={{
            border: 'none',
            background: 'transparent',
            outline: 'none',
            fontSize: 14,
            color: 'var(--text)',
            width: '100%',
            fontFamily: 'inherit',
          }}
        />
        {value && (
          <button
            type="button"
            onMouseDown={(e) => { e.preventDefault(); handleChange(''); inputRef.current?.focus(); }}
            onMouseEnter={(e) => { e.currentTarget.style.background = 'var(--sec)'; }}
            onMouseLeave={(e) => { e.currentTarget.style.background = 'var(--ter)'; }}
            aria-label="Clear search"
            style={{
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'center',
              width: 18,
              height: 18,
              borderRadius: '50%',
              background: 'var(--ter)',
              border: 'none',
              cursor: 'pointer',
              color: 'var(--bg)',
              flexShrink: 0,
              transition: 'background 0.12s ease',
            }}
          >
            <X size={10} />
          </button>
        )}
      </div>

      {/* Floating dropdown card — detached, anchored to the (smaller) bar */}
      {showDropdown && (
        <div
          style={{
            position: 'absolute',
            top: 'calc(100% + 6px)',
            left: 0,
            right: 0,
            background: 'var(--raise)',
            border: '1px solid var(--line)',
            borderRadius: 16,
            boxShadow: '0 8px 28px rgba(0,0,0,0.45)',
            zIndex: 50,
            overflow: 'hidden',
            paddingBottom: 6,
          }}
        >
          {showRecent && (
            <>
              <div
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'space-between',
                  padding: '12px 16px 6px',
                }}
              >
                <span style={{ fontSize: 17, fontWeight: 800, color: 'var(--text)' }}>Recent</span>
                <button
                  type="button"
                  onMouseDown={(e) => { e.preventDefault(); clearRecentSearches(userId); refreshRecent(); }}
                  onMouseEnter={(e) => { e.currentTarget.style.textDecoration = 'underline'; }}
                  onMouseLeave={(e) => { e.currentTarget.style.textDecoration = 'none'; }}
                  style={{
                    background: 'none',
                    border: 'none',
                    cursor: 'pointer',
                    fontSize: 14,
                    fontWeight: 600,
                    color: 'var(--link)',
                    fontFamily: 'inherit',
                    padding: 0,
                  }}
                >
                  Clear all
                </button>
              </div>

              {recent.map((item) => (
                <div
                  key={recentKey(item)}
                  role="button"
                  tabIndex={0}
                  onMouseDown={() => (item.type === 'query' ? commit(item.text) : openUser(item))}
                  style={row}
                  onMouseEnter={(e) => { e.currentTarget.style.background = 'var(--raise)'; }}
                  onMouseLeave={(e) => { e.currentTarget.style.background = 'transparent'; }}
                >
                  {item.type === 'query' ? (
                    <>
                      <Search size={17} style={{ color: 'var(--ter)', flexShrink: 0 }} />
                      <span style={{ flex: 1, minWidth: 0, fontSize: 15, color: 'var(--text)', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                        {item.text}
                      </span>
                    </>
                  ) : (
                    <>
                      <Avatar username={item.username} avatarUrl={item.profile || null} size="sm" />
                      <div style={{ flex: 1, minWidth: 0 }}>
                        <div style={{ fontSize: 15, fontWeight: 600, color: 'var(--text)', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                          {item.name}
                        </div>
                        <div style={{ fontSize: 13, color: 'var(--ter)' }}>@{item.username}</div>
                      </div>
                    </>
                  )}
                  <button
                    type="button"
                    aria-label="Remove"
                    onMouseDown={(e) => { e.preventDefault(); e.stopPropagation(); removeRecentSearch(userId, item); refreshRecent(); }}
                    onMouseEnter={(e) => { e.currentTarget.style.background = 'var(--hover)'; }}
                    onMouseLeave={(e) => { e.currentTarget.style.background = 'transparent'; }}
                    style={removeBtn}
                  >
                    <X size={17} />
                  </button>
                </div>
              ))}
            </>
          )}

          {showResults && (
            <>
              {/* Search for "query" */}
              <button
                type="button"
                onMouseDown={() => commit(value)}
                style={row}
                onMouseEnter={(e) => { e.currentTarget.style.background = 'var(--raise)'; }}
                onMouseLeave={(e) => { e.currentTarget.style.background = 'transparent'; }}
              >
                <Search size={16} style={{ color: 'var(--sec)', flexShrink: 0 }} />
                <span style={{ fontSize: 15, color: 'var(--text)' }}>
                  Search for <strong>&ldquo;{trimmed}&rdquo;</strong>
                </span>
              </button>

              {isLoading && (
                <div style={{ padding: '12px 16px', fontSize: 14, color: 'var(--ter)' }}>
                  Searching…
                </div>
              )}

              {!isLoading && users.map((user: ExploreUser) => (
                <button
                  key={user.userId}
                  type="button"
                  onMouseDown={() => openUser({ userId: user.userId, username: user.username, name: user.name, profile: user.profile })}
                  style={row}
                  onMouseEnter={(e) => { e.currentTarget.style.background = 'var(--raise)'; }}
                  onMouseLeave={(e) => { e.currentTarget.style.background = 'transparent'; }}
                >
                  <Avatar username={user.username} avatarUrl={user.profile || null} size="sm" />
                  <div style={{ flex: 1, minWidth: 0 }}>
                    <div style={{ fontSize: 15, fontWeight: 600, color: 'var(--text)', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                      {user.name}
                    </div>
                    <div style={{ fontSize: 13, color: 'var(--ter)' }}>@{user.username}</div>
                  </div>
                </button>
              ))}

              {/* Go to @query */}
              <button
                type="button"
                onMouseDown={() => commit(value)}
                style={row}
                onMouseEnter={(e) => { e.currentTarget.style.background = 'var(--raise)'; }}
                onMouseLeave={(e) => { e.currentTarget.style.background = 'transparent'; }}
              >
                <span style={{ fontSize: 15, color: 'var(--text)', paddingLeft: 28 }}>
                  Go to <strong>@{trimmed}</strong>
                </span>
              </button>
            </>
          )}
        </div>
      )}
      </div>
      </div>
    </div>
  );
}
