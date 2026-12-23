'use client';

import { usePathname, useRouter } from 'next/navigation';
import { useState, type ReactNode } from 'react';
import { PaneLink, TwoPane } from '@/components/layout/Page';
import { CollectionForm } from '@/components/saved/CollectionForm';
import { Bookmark, Folder, Plus } from '@/components/ui/icons';
import { useCollections } from '@/hooks/useCollections';
import { MAX_COLLECTIONS } from '@/lib/services/collections';
import { shortCount } from '@/lib/utils';

const posts = (n: number) => `${shortCount(n)} ${n === 1 ? 'post' : 'posts'}`;

export default function SavedLayout({ children }: { children: ReactNode }) {
  const pathname = usePathname();
  const router = useRouter();
  const [creating, setCreating] = useState(false);
  const { data, isPending, isError, refetch } = useCollections();
  const collections = data?.data ?? [];
  const isFull = collections.length >= MAX_COLLECTIONS;

  return (
    <TwoPane
      show={pathname === '/bookmarks' ? 'list' : 'page'}
      title="Saved"
      extra={
        <button
          type="button"
          className="icon-button"
          aria-label="New collection"
          title={isFull ? `You can have ${MAX_COLLECTIONS} collections` : 'New collection'}
          disabled={isFull}
          onClick={() => setCreating(true)}
        >
          <Plus size={22} />
        </button>
      }
      list={
        <>
          <PaneLink
            href="/bookmarks/all"
            current={pathname === '/bookmarks' || pathname === '/bookmarks/all'}
            icon={<Bookmark size={20} />}
            title="All saved posts"
            text={data && posts(data.saved_count)}
          />
          {isPending && <span className="bone" style={{ height: 136, borderRadius: 0 }} />}
          {isError && (
            <p role="alert" className="list-note">
              Couldn&apos;t load your collections.{' '}
              <button type="button" className="link" onClick={() => void refetch()}>
                Try again
              </button>
            </p>
          )}
          {collections.map((c) => (
            <PaneLink
              key={c.id}
              href={`/bookmarks/collections/${c.id}`}
              current={pathname === `/bookmarks/collections/${c.id}`}
              icon={<Folder size={20} />}
              title={c.name}
              text={posts(c.item_count)}
            />
          ))}
          {data && collections.length === 0 && (
            <p className="list-note">Collections keep saved posts together, for one course or one project.</p>
          )}
          {creating && (
            <CollectionForm onSaved={(id) => router.push(`/bookmarks/collections/${id}`)} onClose={() => setCreating(false)} />
          )}
        </>
      }
    >
      {children}
    </TwoPane>
  );
}
