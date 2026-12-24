'use client';

import dynamic from 'next/dynamic';
import { useRouter, useSearchParams } from 'next/navigation';
import { Suspense, useState } from 'react';
import { CommunityRow } from '@/components/community/CommunityRow';
import { Page } from '@/components/layout/Page';
import { EndlessList } from '@/components/shared/EndlessList';
import { Check, ChevronDown, Plus } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { useCategories, useCommunitiesToJoin, useJoinedCommunities } from '@/hooks/useCommunities';

const CommunityForm = dynamic(() => import('@/components/community/CommunityForm').then((m) => m.CommunityForm), { ssr: false });

/** How many of the reader's own communities show before "Show all". */
const FEW = 5;

function Communities() {
  const router = useRouter();
  const category = useSearchParams().get('category') ?? '';
  const [creating, setCreating] = useState(false);
  const create = () => setCreating(true);
  return (
    <Page
      title="Communities"
      extra={
        <button type="button" className="button is-small" onClick={create}>
          <Plus size={18} />
          Create
        </button>
      }
      phoneExtra={
        <button type="button" className="icon-button" aria-label="Create a community" onClick={create}>
          <Plus size={22} />
        </button>
      }
    >
      <Joined />
      <ToJoin key={category} category={category} onCreate={create} />
      {creating && <CommunityForm onClose={() => setCreating(false)} onSaved={(id) => router.push(`/communities/${id}`)} />}
    </Page>
  );
}

function Joined() {
  const { data: communities, isError, refetch } = useJoinedCommunities();
  const [showsAll, setShowsAll] = useState(false);
  if (isError && !communities) {
    return (
      <p role="alert" className="list-note">
        Couldn&apos;t load your communities.{' '}
        <button type="button" className="link" onClick={() => void refetch()}>
          Try again
        </button>
      </p>
    );
  }
  if (!communities?.length) return null;
  return (
    <section>
      <header className="search-title">
        <h2>Your communities</h2>
        {communities.length > FEW && (
          <button type="button" className="button is-plain is-small" onClick={() => setShowsAll(!showsAll)}>
            {showsAll ? 'Show fewer' : `Show all ${communities.length}`}
          </button>
        )}
      </header>
      <ul>
        {(showsAll ? communities : communities.slice(0, FEW)).map((community) => (
          <li key={community.community_id}>
            <CommunityRow community={community} />
          </li>
        ))}
      </ul>
    </section>
  );
}

function ToJoin({ category, onCreate }: { category: string; onCreate: () => void }) {
  const router = useRouter();
  const { data: categories = [] } = useCategories();
  const query = useCommunitiesToJoin(category);
  const joined = useJoinedCommunities().data;
  const name = categories.find((c) => c.id === category)?.name;
  const isIn = !!joined?.some((c) => !category || c.category === name);
  const choose = (id: string) => router.replace(id ? `/communities?category=${id}` : '/communities', { scroll: false });

  return (
    <section>
      <header className="search-title">
        <h2>You could join</h2>
        <Menu
          label="Category"
          width={220}
          trigger={(props) => (
            <button {...props} className="button is-plain is-small">
              {name ?? 'All categories'}
              <ChevronDown size={16} />
            </button>
          )}
        >
          {[{ id: '', name: 'All categories' }, ...categories].map(({ id, name: label }) => (
            <MenuItem key={id} checked={id === category} icon={id === category && <Check size={18} />} onSelect={() => choose(id)}>
              {label}
            </MenuItem>
          ))}
        </Menu>
      </header>
      <EndlessList
        query={query}
        id={(c) => c.community_id}
        row={(c) => <CommunityRow community={c} />}
        empty={
          <Empty
            title={isIn ? 'You joined them all' : name ? `No communities in ${name}` : 'No communities yet'}
            text={isIn ? 'Missing one? Start it yourself.' : 'Nobody has started one yet.'}
          >
            <button type="button" className="button is-solid" onClick={onCreate}>
              Create one
            </button>
          </Empty>
        }
      />
    </section>
  );
}

export default function CommunitiesPage() {
  return (
    <Suspense>
      <Communities />
    </Suspense>
  );
}
