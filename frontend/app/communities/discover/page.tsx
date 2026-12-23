'use client';

import { useState, useEffect, useRef } from 'react';
import { useRouter } from 'next/navigation';
import { Icon } from '@/components/ui/Icon';
import { CommunityDiscoverCard } from '@/components/community/CommunityDiscoverCard';
import { CommunityThreadCard } from '@/components/community/CommunityThreadCard';
import { CategoryFilterRow } from '@/components/community/CategoryFilterRow';
import { EmptyState } from '@/components/shared/EmptyState';
import {
  useDiscoverCommunities,
  useCategories,
  useSearchCommunityThreadsTop,
  useSearchCommunityThreadsLatest,
} from '@/hooks/useCommunities';

type SearchTab = 'communities' | 'top' | 'latest';

export default function DiscoverCommunitiesPage() {
  const router = useRouter();
  const [inputValue, setInputValue] = useState('');
  const [query, setQuery] = useState('');
  const [searchTab, setSearchTab] = useState<SearchTab>('communities');
  const [categoryId, setCategoryId] = useState<string | undefined>(undefined);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    inputRef.current?.focus();
  }, []);

  useEffect(() => {
    const t = setTimeout(() => setQuery(inputValue.trim()), 400);
    return () => clearTimeout(t);
  }, [inputValue]);

  const discoverQuery = useDiscoverCommunities(query ? { query } : { categoryId });
  const { data: categoriesData } = useCategories();
  const topThreadsQuery = useSearchCommunityThreadsTop(query);
  const latestThreadsQuery = useSearchCommunityThreadsLatest(query);

  const communities = discoverQuery.data ?? [];
  const categories = categoriesData?.data ?? [];
  const isSearching = query.length > 0;
  const moreButton = discoverQuery.hasNextPage && (
    <button
      type="button"
      onClick={() => void discoverQuery.fetchNextPage()}
      disabled={discoverQuery.isFetchingNextPage}
      style={{ width: '100%', minHeight: 44, border: 'none', background: 'none', color: 'var(--text)', fontSize: 14, cursor: 'pointer' }}
    >
      {discoverQuery.isFetchingNextPage ? 'Loading' : 'Show more'}
    </button>
  );

  return (
    <div style={{ minHeight: '100vh', background: 'var(--bg)' }}>
      {/* Header */}
      <div
        style={{
          position: 'sticky',
          top: 0,
          zIndex: 10,
          backdropFilter: 'blur(12px)',
          borderBottom: isSearching ? 'none' : '1px solid var(--border)',
          padding: '20px 14px',
          display: 'flex',
          gap: 10,
          alignItems: 'center',
        }}
      >
        <button
          onClick={() => router.back()}
          className="btn-ghost"
          style={{
            border: 'none',
            cursor: 'pointer',
            padding: '4px 6px',
            color: 'var(--text)',
            fontSize: 20,
            lineHeight: 1,
            flexShrink: 0,
          }}
        >
          ←
        </button>

        <div style={{ flex: 1, position: 'relative' }}>
          <span
            style={{
              position: 'absolute',
              left: 11,
              top: '50%',
              transform: 'translateY(-50%)',
              color: 'var(--text-tertiary)',
              pointerEvents: 'none',
              display: 'flex',
              alignItems: 'center',
            }}
          >
            <Icon name="search" size={15} />
          </span>
          <input
            ref={inputRef}
            value={inputValue}
            onChange={(e) => setInputValue(e.target.value)}
            placeholder="Search for Communities and Posts"
            style={{
              width: '100%',
              padding: '9px 36px 9px 36px',
              borderRadius: 999,
              border: '1px solid var(--border)',
              background: 'var(--bg-subtle)',
              color: 'var(--text)',
              fontSize: 14,
              outline: 'none',
              boxSizing: 'border-box',
            }}
          />
          {inputValue && (
            <button
              onClick={() => { setInputValue(''); setQuery(''); inputRef.current?.focus(); }}
              className="hover-dim"
              style={{
                position: 'absolute',
                right: 10,
                top: '50%',
                transform: 'translateY(-50%)',
                background: 'var(--text-tertiary)',
                border: 'none',
                borderRadius: '50%',
                width: 18,
                height: 18,
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                cursor: 'pointer',
                color: 'var(--bg)',
                fontSize: 11,
                fontWeight: 700,
                padding: 0,
              }}
            >
              ✕
            </button>
          )}
        </div>
      </div>

      {isSearching ? (
        <>
          {/* Search tabs */}
          <div style={{ display: 'flex', borderBottom: '1px solid var(--border)' }}>
            {(['communities', 'top', 'latest'] as SearchTab[]).map((tab) => (
              <button
                key={tab}
                onClick={() => setSearchTab(tab)}
                className="btn-ghost"
                style={{
                  flex: 1,
                  padding: '12px 0',
                  border: 'none',
                  borderBottom: searchTab === tab ? '2px solid var(--text)' : '2px solid transparent',
                  color: searchTab === tab ? 'var(--text)' : 'var(--text-tertiary)',
                  fontSize: 14,
                  fontWeight: searchTab === tab ? 700 : 400,
                  cursor: 'pointer',
                  textTransform: 'capitalize',
                }}
              >
                {tab.charAt(0).toUpperCase() + tab.slice(1)}
              </button>
            ))}
          </div>

          {searchTab === 'communities' && (
            <>
              {discoverQuery.isLoading && (
                <div style={{ padding: 32, textAlign: 'center', color: 'var(--text-tertiary)', fontSize: 14 }}>Loading...</div>
              )}
              {discoverQuery.isError && (
                <EmptyState title="Search failed" subtitle="Could not search communities." />
              )}
              {!discoverQuery.isLoading && !discoverQuery.isError && (
                communities.length === 0 ? (
                  <EmptyState title="No communities found" subtitle={`No results for "${query}"`} />
                ) : (
                  <div style={{ paddingTop: 4, paddingBottom: 16 }}>
                    {communities.map((c) => (
                      <CommunityDiscoverCard
                        key={c.community_id}
                        community={c}
                        onClick={() => router.push(`/communities/${c.community_id}`)}
                      />
                    ))}
                    {moreButton}
                  </div>
                )
              )}
            </>
          )}

          {searchTab === 'top' && (
            <>
              {topThreadsQuery.isLoading && (
                <div style={{ padding: 32, textAlign: 'center', color: 'var(--text-tertiary)', fontSize: 14 }}>Loading...</div>
              )}
              {topThreadsQuery.isError && (
                <EmptyState title="Search failed" subtitle="Could not fetch top threads." />
              )}
              {!topThreadsQuery.isLoading && !topThreadsQuery.isError && (
                (topThreadsQuery.data?.data ?? []).length === 0 ? (
                  <EmptyState title="No threads found" subtitle={`No top results for "${query}"`} />
                ) : (
                  (topThreadsQuery.data?.data ?? []).map((thread) => (
                    <CommunityThreadCard key={thread.id} thread={thread} />
                  ))
                )
              )}
            </>
          )}

          {searchTab === 'latest' && (
            <>
              {latestThreadsQuery.isLoading && (
                <div style={{ padding: 32, textAlign: 'center', color: 'var(--text-tertiary)', fontSize: 14 }}>Loading...</div>
              )}
              {latestThreadsQuery.isError && (
                <EmptyState title="Search failed" subtitle="Could not fetch latest threads." />
              )}
              {!latestThreadsQuery.isLoading && !latestThreadsQuery.isError && (
                (latestThreadsQuery.data?.data ?? []).length === 0 ? (
                  <EmptyState title="No threads found" subtitle={`No latest results for "${query}"`} />
                ) : (
                  (latestThreadsQuery.data?.data ?? []).map((thread) => (
                    <CommunityThreadCard key={thread.id} thread={thread} />
                  ))
                )
              )}
            </>
          )}
        </>
      ) : (
        <>
          <div
            style={{
              padding: '18px 16px 10px',
              fontSize: 20,
              fontWeight: 800,
              color: 'var(--text)',
              letterSpacing: '-0.02em',
            }}
          >
            Discover Communities
          </div>

          {/* Category filter strip */}
          <CategoryFilterRow
            categories={categories}
            selectedId={categoryId}
            onSelect={setCategoryId}
            showBorderTop={false}
          />


          {discoverQuery.isLoading && (
            <div style={{ padding: 32, textAlign: 'center', color: 'var(--text-tertiary)', fontSize: 14 }}>Loading...</div>
          )}
          {discoverQuery.isError && (
            <EmptyState title="Failed to load" subtitle="Could not fetch communities." />
          )}
          {!discoverQuery.isLoading && !discoverQuery.isError && (
            communities.length === 0 ? (
              <EmptyState title="No communities yet" subtitle="Be the first to create one." />
            ) : (
              <div style={{ paddingTop: 4, paddingBottom: 16 }}>
                {communities.map((c) => (
                  <CommunityDiscoverCard
                    key={c.community_id}
                    community={c}
                    onClick={() => router.push(`/communities/${c.community_id}`)}
                  />
                ))}
                {moreButton}
              </div>
            )
          )}
        </>
      )}
    </div>
  );
}
