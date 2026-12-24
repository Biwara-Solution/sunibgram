'use client';

import { useState } from 'react';
import { CollectionForm } from '@/components/saved/CollectionForm';
import { Plus } from '@/components/ui/icons';
import { Modal } from '@/components/ui/Modal';
import { useCollections, useInCollection } from '@/hooks/useCollections';
import { MAX_COLLECTIONS } from '@/lib/services/collections';

export function SaveToCollection({ postId, onClose }: { postId: number; onClose: () => void }) {
  const list = useCollections(postId);
  const put = useInCollection();
  const [naming, setNaming] = useState(false);
  const collections = list.data?.data ?? [];

  return (
    <Modal title="Save to a collection" closeLabel="Done" width={420} onClose={onClose}>
      <div style={{ padding: '8px 20px 16px' }}>
        {list.isPending && <span className="bone" style={{ height: 132 }} />}
        {list.isError && (
          <p role="alert" className="error-text">
            Couldn&apos;t load your collections.{' '}
            <button type="button" onClick={() => void list.refetch()}>
              Try again
            </button>
          </p>
        )}
        {collections.map((c) => (
          <label key={c.id} className="choice" style={{ minHeight: 52 }}>
            <span className="truncate" style={{ flex: 1, fontWeight: 500 }}>
              {c.name}
            </span>
            <input
              type="checkbox"
              checked={c.has_post}
              onChange={(e) => put.mutate({ collectionId: c.id, postId, on: e.target.checked })}
            />
          </label>
        ))}
        {list.data && collections.length === 0 && (
          <p style={{ padding: '12px 0', color: 'var(--sec)' }}>
            Collections keep saved posts together, for one course or one project.
          </p>
        )}
        {list.data && collections.length < MAX_COLLECTIONS && (
          <button type="button" className="button" style={{ marginTop: 8 }} onClick={() => setNaming(true)}>
            <Plus size={18} /> New collection
          </button>
        )}
      </div>
      {naming && (
        <CollectionForm
          onSaved={(collectionId) => put.mutate({ collectionId, postId, on: true })}
          onClose={() => setNaming(false)}
        />
      )}
    </Modal>
  );
}
