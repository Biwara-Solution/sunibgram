'use client';

import { useState } from 'react';
import { Plus } from '@/components/ui/icons';
import { Modal } from '@/components/ui/Modal';
import {
  useAddThreadToBookmarkCollection,
  useBookmarkCollections,
  useCreateBookmarkCollection,
} from '@/hooks/useBookmarkCollections';
import { useThreadActions } from '@/hooks/useThreadActions';
import { MAX_COLLECTION_NAME_LENGTH, MAX_COLLECTIONS_PER_USER } from '@/lib/services/bookmarkCollections';
import type { ThreadItem } from '@/lib/services/threads';
import { postIdOf } from '@/lib/threadCache';
import { toast } from 'sonner';

export function SaveToCollection({ post, onClose }: { post: ThreadItem; onClose: () => void }) {
  const list = useBookmarkCollections();
  const create = useCreateBookmarkCollection();
  const add = useAddThreadToBookmarkCollection();
  const act = useThreadActions(post);
  const [naming, setNaming] = useState(false);
  const [name, setName] = useState('');
  const [failed, setFailed] = useState(false);
  const collections = list.data?.data ?? [];
  const threadId = postIdOf(post);

  const saveIn = async (collectionId: number, collectionName: string) => {
    setFailed(false);
    try {
      await add.mutateAsync({ collectionId, threadId });
    } catch (e) {
      // Already in it is what the reader asked for.
      if (!(e instanceof Error && e.message.includes('already'))) {
        setFailed(true);
        return;
      }
    }
    if (!post.is_bookmarked) act('save');
    toast(`Saved in ${collectionName}`);
    onClose();
  };

  const createAndSave = async (e: React.FormEvent) => {
    e.preventDefault();
    setFailed(false);
    try {
      const made = await create.mutateAsync({ name: name.trim() });
      await saveIn(made.collection_id, name.trim());
    } catch {
      setFailed(true);
    }
  };

  return (
    <Modal title="Save to a collection" width={420} onClose={onClose}>
      <div style={{ padding: 12 }}>
        {list.isLoading && <span className="bone" style={{ height: 132 }} />}
        {list.isError && (
          <p role="alert" className="error-text">
            Couldn&apos;t load your collections.
          </p>
        )}
        {collections.map((c) => (
          <button key={c.id} type="button" className="menu-item" disabled={add.isPending} onClick={() => void saveIn(c.id, c.name)}>
            <span className="truncate">{c.name}</span>
            <span style={{ color: 'var(--ter)', fontWeight: 400 }}>{c.item_count}</span>
          </button>
        ))}
        {list.isSuccess && collections.length === 0 && !naming && (
          <p style={{ padding: 12, color: 'var(--sec)' }}>Collections keep saved posts together, for one course or one project.</p>
        )}
        {naming ? (
          <form onSubmit={createAndSave} style={{ display: 'flex', alignItems: 'end', gap: 8, padding: '8px 12px' }}>
            <label className="field" style={{ flex: 1 }}>
              <span>Name</span>
              <input autoFocus value={name} maxLength={MAX_COLLECTION_NAME_LENGTH} onChange={(e) => setName(e.target.value)} />
            </label>
            <button type="submit" className="button is-solid" disabled={!name.trim() || create.isPending || add.isPending}>
              Save
            </button>
          </form>
        ) : (
          collections.length < MAX_COLLECTIONS_PER_USER && (
            <button type="button" className="menu-item" onClick={() => setNaming(true)}>
              New collection <Plus size={19} />
            </button>
          )
        )}
        {failed && (
          <p role="alert" className="error-text" style={{ padding: '0 12px' }}>
            Couldn&apos;t save it there. Try again.
          </p>
        )}
      </div>
    </Modal>
  );
}
