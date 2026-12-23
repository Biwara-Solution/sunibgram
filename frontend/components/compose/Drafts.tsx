'use client';

import { useState } from 'react';
import { Trash2 } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { Modal } from '@/components/ui/Modal';
import { deleteDraft, readDrafts, type Draft } from '@/lib/drafts';

interface DraftsProps {
  userId: number;
  onPick: (draft: Draft) => void;
  onClose: () => void;
}

function savedOn(savedAt: number): string {
  const date = new Date(savedAt);
  return date.toDateString() === new Date().toDateString()
    ? `Today, ${date.toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' })}`
    : date.toLocaleDateString('en-GB', { day: 'numeric', month: 'short' });
}

export function Drafts({ userId, onPick, onClose }: DraftsProps) {
  const [drafts, setDrafts] = useState(() => readDrafts(userId));
  return (
    <Modal title="Drafts" closeLabel="Back" width={480} onClose={onClose}>
      {drafts.length === 0 ? (
        <Empty title="No drafts" text="Close a post before you send it, and you can keep it here." />
      ) : (
        <>
          <ul className="draft-list">
            {drafts.map((draft) => {
              const text = draft.parts.map((p) => p.text.trim()).find(Boolean) ?? 'Poll';
              return (
                <li key={draft.id}>
                  <button type="button" onClick={() => onPick(draft)}>
                    <span className="truncate">{text}</span>
                    <span>{savedOn(draft.savedAt)}</span>
                  </button>
                  <button
                    type="button"
                    className="icon-button"
                    aria-label={`Delete draft: ${text.slice(0, 40)}`}
                    onClick={() => {
                      deleteDraft(userId, draft.id);
                      setDrafts(readDrafts(userId));
                    }}
                  >
                    <Trash2 size={20} />
                  </button>
                </li>
              );
            })}
          </ul>
          <p className="list-note">Drafts stay on this device, without photos.</p>
        </>
      )}
    </Modal>
  );
}
