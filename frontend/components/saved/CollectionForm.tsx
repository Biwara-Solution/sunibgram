'use client';

import { useId, useState } from 'react';
import { Modal } from '@/components/ui/Modal';
import { useSaveCollection } from '@/hooks/useCollections';
import { errorText } from '@/lib/errorText';
import { MAX_COLLECTION_NAME, type Collection } from '@/lib/services/collections';
import { offWhile } from '@/lib/offWhile';

interface CollectionFormProps {
  /** Without it, the window makes a new collection. */
  collection?: Collection;
  onSaved?: (id: number) => void;
  onClose: () => void;
}

export function CollectionForm({ collection, onSaved, onClose }: CollectionFormProps) {
  const id = useId();
  const save = useSaveCollection();
  const [name, setName] = useState(collection?.name ?? '');
  const [description, setDescription] = useState(collection?.description ?? '');

  return (
    <Modal
      title={collection ? 'Edit collection' : 'New collection'}
      closeLabel="Cancel"
      width={440}
      onClose={onClose}
      footer={
        <>
          {save.isError && (
            <p role="alert" className="error-text">
              {errorText(save.error, 'The collection was not saved. Try again.')}
            </p>
          )}
          <button type="submit" form={id} className="button is-solid" {...offWhile(!name.trim() || save.isPending)}>
            {collection ? 'Save changes' : 'Create collection'}
          </button>
        </>
      }
    >
      <form
        id={id}
        style={{ display: 'grid', gap: 16, padding: 20 }}
        onSubmit={(e) => {
          e.preventDefault();
          save.mutate(
            { id: collection?.id, name: name.trim(), description: description.trim() || undefined },
            {
              onSuccess: (savedId) => {
                onSaved?.(savedId);
                onClose();
              },
            },
          );
        }}
      >
        <label className="field">
          <span>Name</span>
          <input
            data-autofocus
            value={name}
            maxLength={MAX_COLLECTION_NAME}
            placeholder="For example, Study resources"
            onChange={(e) => setName(e.target.value)}
          />
          <small>Up to {MAX_COLLECTION_NAME} characters.</small>
        </label>
        <label className="field">
          <span>What goes in it?</span>
          <textarea
            rows={3}
            value={description}
            maxLength={200}
            placeholder="Optional"
            onChange={(e) => setDescription(e.target.value)}
          />
        </label>
      </form>
    </Modal>
  );
}
