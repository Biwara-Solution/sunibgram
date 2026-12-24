'use client';

import dynamic from 'next/dynamic';
import Link from 'next/link';
import { useRouter, useSearchParams } from 'next/navigation';
import { Suspense, useState } from 'react';
import { Page } from '@/components/layout/Page';
import { SearchField } from '@/components/search/SearchField';
import { DAYS, SearchFilters } from '@/components/search/SearchFilters';
import { Communities, Events, People, Posts, Top } from '@/components/search/SearchResults';
import { SearchStart } from '@/components/search/SearchStart';
import { Filter, Link2, MoreHorizontal, Plus } from '@/components/ui/icons';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { useFaculties } from '@/hooks/useSearch';
import { copyLink } from '@/lib/copyLink';
import { cleanTopic } from '@/lib/feedText';
import { MAX_TOPIC, MIN_TOPIC } from '@/lib/services/feeds';
import type { PostFilters } from '@/lib/services/explore';

const FeedForm = dynamic(() => import('@/components/feed/FeedForm').then((m) => m.FeedForm), { ssr: false });

const TABS = { top: 'Top', newest: 'Newest', people: 'People', communities: 'Communities', events: 'Events' };
type Tab = keyof typeof TABS;

function searchUrl(q: string, tab: Tab = 'top', filters: PostFilters = {}) {
  if (!q) return '/explore';
  const params = new URLSearchParams({ q });
  if (tab !== 'top') params.set('tab', tab);
  for (const [name, value] of Object.entries(filters)) if (value) params.set(name, value);
  return `/explore?${params}`;
}

function ActiveFilters({ filters, onClear }: { filters: PostFilters; onClear: () => void }) {
  const faculties = useFaculties().data;
  const faculty = filters.faculty && (faculties?.find((f) => String(f.faculty_id) === filters.faculty)?.faculty_name ?? 'one faculty');
  const parts = [faculty, filters.days && DAYS[filters.days], filters.from && `from ${filters.from}`].filter(Boolean);
  return (
    <p className="search-active">
      <span>{parts.join(', ')}</span>
      <button type="button" className="button is-plain is-small" onClick={onClear}>
        Clear filters
      </button>
    </p>
  );
}

function SearchPage() {
  const router = useRouter();
  const params = useSearchParams();
  const [choosing, setChoosing] = useState(false);
  const [making, setMaking] = useState(false);
  const q = (params.get('q') ?? '').trim();
  const asked = params.get('tab') ?? '';
  const tab = asked in TABS ? (asked as Tab) : 'top';
  const showsPosts = q !== '' && (tab === 'top' || tab === 'newest');

  const filters: PostFilters = {};
  const [faculty, days, from] = [params.get('faculty'), params.get('days'), params.get('from')];
  if (faculty && /^\d+$/.test(faculty)) filters.faculty = faculty;
  if (days && days in DAYS) filters.days = days;
  if (from) filters.from = from;
  const isFiltered = Object.keys(filters).length > 0;

  const setFilters = (next: PostFilters) => {
    setChoosing(false);
    router.replace(searchUrl(q, tab, next));
  };

  const filterButton = showsPosts && (
    <button type="button" className="icon-button" aria-label="Filters" onClick={() => setChoosing(true)}>
      <Filter size={20} />
    </button>
  );

  const topic = cleanTopic(q);
  const menu = (withFilters: boolean) =>
    q && (
      <Menu
        label="Search options"
        width={270}
        trigger={(props) => (
          <button {...props} className="icon-button" aria-label="Search options">
            <MoreHorizontal size={22} />
          </button>
        )}
      >
        {withFilters && showsPosts && (
          <MenuItem icon={<Filter size={19} />} onSelect={() => setChoosing(true)}>
            Filters
          </MenuItem>
        )}
        {topic.length >= MIN_TOPIC && topic.length <= MAX_TOPIC && (
          <MenuItem icon={<Plus size={19} />} onSelect={() => setMaking(true)}>
            Make a feed from this
          </MenuItem>
        )}
        <MenuItem icon={<Link2 size={19} />} onSelect={() => copyLink(searchUrl(q, tab, filters))}>
          Copy link
        </MenuItem>
      </Menu>
    );

  return (
    <Page
      title="Search"
      extra={
        <>
          {filterButton}
          {menu(false)}
        </>
      }
      // The phone bar has room for one button.
      phoneExtra={menu(true) || <span />}
    >
      <SearchField q={q} onSearch={(words) => router.push(searchUrl(words))}>
        {q ? (
          <>
            <nav className="tabs" aria-label={`Results for ${q}`}>
              {(Object.keys(TABS) as Tab[]).map((id) => (
                <Link
                  key={id}
                  replace
                  scroll={false}
                  href={searchUrl(q, id, id === 'top' || id === 'newest' ? filters : {})}
                  aria-current={tab === id ? 'page' : undefined}
                >
                  {TABS[id]}
                </Link>
              ))}
            </nav>
            {showsPosts && isFiltered && <ActiveFilters filters={filters} onClear={() => setFilters({})} />}
            {tab === 'top' && (isFiltered ? <Posts key={q} sort="top" q={q} filters={filters} /> : <Top key={q} q={q} />)}
            {tab === 'newest' && <Posts key={q} sort="latest" q={q} filters={filters} />}
            {tab === 'people' && <People key={q} q={q} />}
            {tab === 'communities' && <Communities key={q} q={q} />}
            {tab === 'events' && <Events key={q} q={q} />}
          </>
        ) : (
          <SearchStart />
        )}
      </SearchField>
      {making && <FeedForm topic={topic} onClose={() => setMaking(false)} />}
      {choosing && <SearchFilters filters={filters} onChange={setFilters} onClose={() => setChoosing(false)} />}
    </Page>
  );
}

export default function ExplorePage() {
  return (
    <Suspense>
      <SearchPage />
    </Suspense>
  );
}
