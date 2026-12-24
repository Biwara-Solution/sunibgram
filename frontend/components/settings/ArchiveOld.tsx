'use client';

import { useState } from 'react';
import { toast } from 'sonner';
import { Ask, Modal } from '@/components/ui/Modal';
import { useArchiveAfter, useCountOldPosts } from '@/hooks/useArchive';
import { offWhile } from '@/lib/offWhile';

export const ARCHIVE_AFTER = [
  { days: 0, label: 'Never' },
  { days: 30, label: '30 days' },
  { days: 90, label: '90 days' },
  { days: 365, label: '1 year' },
];

/** Chooses when old posts go to the archive by themselves. It says first how many leave now. */
export function ArchiveOld({ now, onClose }: { now: number; onClose: () => void }) {
  const [days, setDays] = useState(now);
  const [asking, setAsking] = useState(false);
  const old = useCountOldPosts(asking ? days : 0);
  const save = useArchiveAfter();
  const label = ARCHIVE_AFTER.find((c) => c.days === days)?.label;
  const count = old.data?.count;
  const submit = () =>
    save.mutate(days, {
      onSuccess: () => {
        onClose();
        toast(days ? `Posts go to your archive after ${label}` : 'Old posts stay');
      },
    });

  if (asking) {
    return (
      <Ask
        title={`Archive posts older than ${label}?`}
        text={
          old.isError
            ? "Couldn't count your posts. You can restore every post."
            : count === undefined
              ? 'Counting your posts.'
              : count === 0
                ? 'None of your posts is that old yet. Later ones leave when they are.'
                : `This hides ${count === 1 ? '1 post' : `${count} posts`} now. You can restore ${count === 1 ? 'it' : 'them'}.`
        }
        ok={count === 0 ? 'Turn on' : 'Archive them'}
        busy={save.isPending || old.isPending}
        error={save.isError ? "Couldn't save. Try again." : undefined}
        onOk={submit}
        onClose={() => setAsking(false)}
      />
    );
  }
  return (
    <Modal
      title="Archive old posts"
      width={420}
      onClose={onClose}
      footer={
        <button
          type="button"
          className="button is-solid"
          style={{ width: '100%' }}
          {...offWhile(days === now || save.isPending)}
          onClick={() => (days ? setAsking(true) : submit())}
        >
          Save
        </button>
      }
    >
      <div style={{ padding: '16px 20px' }}>
        <fieldset className="choices">
          <legend style={{ fontWeight: 600 }}>Archive my posts after</legend>
          {ARCHIVE_AFTER.map((choice) => (
            <label key={choice.days} className="choice">
              <input type="radio" name="after" checked={days === choice.days} onChange={() => setDays(choice.days)} />
              {choice.label}
            </label>
          ))}
        </fieldset>
        <p style={{ marginTop: 6, color: 'var(--ter)', fontSize: 13.5 }}>Pinned posts stay.</p>
        {save.isError && (
          <p role="alert" className="error-text">
            Couldn&apos;t save. Try again.
          </p>
        )}
      </div>
    </Modal>
  );
}
